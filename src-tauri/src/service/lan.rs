use crate::config::DEVICE_UDP_PORT;
use crate::ipc::emit::{emit_device_ids, emit_lan_is_running};
use get_if_addrs::{get_if_addrs, IfAddr, Ifv4Addr};
use md5::{Digest, Md5};
use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock};
use std::time::{Instant, Duration as StdDuration};
use tokio::net::UdpSocket;
use tokio::sync::Mutex;
use tokio::task::JoinHandle;
use tokio::time::{sleep, timeout, Duration};
use uuid::Uuid;

pub static LAN_SERVICE: LazyLock<Mutex<LanService>> = 
    LazyLock::new(|| Mutex::new(LanService::new()));
// 存储设备ID和最后更新时间
type DeviceInfo = (u32, Instant);
pub static DEVICE_IDS: LazyLock<Mutex<HashMap<u32, Instant>>> = 
    LazyLock::new(|| Mutex::new(HashMap::new()));

// 设备ID的过期时间（5秒）
const DEVICE_EXPIRY_DURATION: StdDuration = StdDuration::from_secs(5);

pub struct LanService {
    is_running: Arc<Mutex<bool>>,
    should_run: Arc<AtomicBool>,
    listener: Option<JoinHandle<()>>,
    broadcaster: Option<JoinHandle<()>>,
}

impl LanService {
    pub fn new() -> Self {
        let is_running = Arc::new(Mutex::new(false));
        let should_run = Arc::new(AtomicBool::new(false));
        let service = Self {
            is_running: Arc::clone(&is_running),
            should_run: Arc::clone(&should_run),
            listener: None,
            broadcaster: None,
        };

        let is_running_clone = Arc::clone(&service.is_running);
        tokio::spawn(async move {
            loop {
                let v = { *is_running_clone.lock().await };
                emit_lan_is_running(v);
                sleep(Duration::from_secs(1)).await;
            }
        });

        service
    }

    /// 开启服务
    pub async fn start(&mut self) -> Result<(), String> {
        let mut is_listening = self.is_running.lock().await;

        if is_listening.clone() {
            #[cfg(debug_assertions)]
            println!("[DEBUG] LanService already running");

            return Ok(());
        }

        #[cfg(debug_assertions)]
        println!("[DEBUG] LanService ready start");

        self.should_run.store(true, Ordering::Relaxed);

        let socket = Arc::new(
            UdpSocket::bind("0.0.0.0:0")
                .await
                .map_err(|e| format!("Failed to bind socket: {}", e))?,
        );
        let _ = socket.set_broadcast(true);

        let broadcaster_socket = Arc::clone(&socket);
        let broadcaster_run_flag = Arc::clone(&self.should_run);
        self.broadcaster.replace(tokio::spawn(async move {
            while broadcaster_run_flag.load(Ordering::Relaxed) {
                broadcaste(&broadcaster_socket).await;
                sleep(Duration::from_secs(1)).await;
            }
        }));

        let listener_socket = Arc::clone(&socket);
        let listener_run_flag = Arc::clone(&self.should_run);
        self.listener.replace(tokio::spawn(async move {
            let mut buf: Vec<u8> = vec![0u8; 4096];
            while listener_run_flag.load(Ordering::Relaxed) {
                listen(&listener_socket, &mut buf).await;
            }
        }));

        // 启动设备ID过期清理任务
        let cleanup_run_flag = Arc::clone(&self.should_run);
        tokio::spawn(async move {
            while cleanup_run_flag.load(Ordering::Relaxed) {
                cleanup_expired_devices().await;
                sleep(Duration::from_secs(1)).await;
            }
        });

        *is_listening = true;

        #[cfg(debug_assertions)]
        println!("[DEBUG] LanService start success");

        Ok(())
    }

    /// 停止服务
    pub async fn stop(&mut self) -> Result<(), String> {
        let mut is_running = self.is_running.lock().await;
        if !is_running.clone() {
            #[cfg(debug_assertions)]
            println!("[DEBUG] LanService already stopped");

            return Ok(());
        }

        #[cfg(debug_assertions)]
        println!("[DEBUG] LanService ready stop");

        self.should_run.store(false, Ordering::Relaxed);

        if let Some(broadcaster) = self.broadcaster.take() {
            let _ = broadcaster.await;
        }

        if let Some(listener) = self.listener.take() {
            let _ = listener.await;
        }

        device_ids_caler().await;

        *is_running = false;

        #[cfg(debug_assertions)]
        println!("[DEBUG] LanService stop success");

        Ok(())
    }
}

/// 广播设备
async fn broadcaste(socket: &UdpSocket) {
    let Ok(addr) = socket.local_addr() else {
        #[cfg(debug_assertions)]
        if let Err(e) = socket.local_addr() {
            eprintln!("Failed to get socket addr: {}", e);
        }
        return;
    };

    let port = addr.port();

    let Ok(interfaces) = get_if_addrs() else {
        #[cfg(debug_assertions)]
        if let Err(e) = get_if_addrs() {
            eprintln!("Failed to get interfaces: {}", e);
            return;
        }
        return;
    };

    for interface in interfaces {
        if let IfAddr::V4(addr) = interface.addr {
            if addr.ip.is_loopback() || addr.ip.is_unspecified() {
                continue;
            }

            let broadcast = get_broadcast(addr);

            let target = format!("{}:{}", broadcast, DEVICE_UDP_PORT);

            #[cfg(debug_assertions)]
            println!("send address {}", &target);

            let data = udp_data(port);

            if let Err(e) = socket.send_to(&data, &target).await {
                #[cfg(debug_assertions)]
                eprintln!("send address {:?} failed {:?}", target, e);
            }
        }
    }
}

/// 监听设备广播
async fn listen(socket: &UdpSocket, buf: &mut [u8]) {
    match timeout(Duration::from_millis(500), socket.recv_from(buf)).await {
        Ok(Ok((len, addr))) => {
            let msg_buffer = &buf[..len];

            #[cfg(debug_assertions)]
            let msg = String::from_utf8_lossy(msg_buffer).to_string();

            #[cfg(debug_assertions)]
            println!("udp discovery from {}:{} {}", addr.ip(), addr.port(), msg);

            let local_port = socket.local_addr().map(|a| a.port()).unwrap_or(0);
            if local_port != 0 && check_udp_data(msg_buffer, local_port) {
                device_ids_change(addr.ip().clone()).await;
            }
        }
        Ok(Err(_e)) => {}
        Err(_timeout) => {}
    }
}

/// 修改设备ID列表
async fn device_ids_change(ip: IpAddr) {
    if let IpAddr::V4(ip) = ip {
        let id = ip.to_bits();
        let mut device_ids = DEVICE_IDS.lock().await;
        let now = Instant::now();
        device_ids.insert(id, now);
        // 推送所有活跃设备ID
        emit_active_device_ids().await;
    }
}

/// 清除设备ID列表
async fn device_ids_caler() {
    let mut device_ids = DEVICE_IDS.lock().await;
    device_ids.clear();
    emit_device_ids(Vec::new());
}

/// 清理过期设备ID
async fn cleanup_expired_devices() {
    let mut device_ids = DEVICE_IDS.lock().await;
    let now = Instant::now();
    let mut expired_ids = Vec::new();

    // 找出所有过期设备
    for (id, last_seen) in device_ids.iter() {
        if now.duration_since(*last_seen) > DEVICE_EXPIRY_DURATION {
            expired_ids.push(*id);
        }
    }

    // 移除过期设备
    for id in &expired_ids {
        device_ids.remove(id);
    }

    // 如果有设备被移除，推送更新后的设备列表
    if !expired_ids.is_empty() {
        emit_active_device_ids().await;
    }
}

/// 推送当前活跃的设备ID列表
async fn emit_active_device_ids() {
    let device_ids = DEVICE_IDS.lock().await;
    let active_ids: Vec<u32> = device_ids.keys().cloned().collect();
    emit_device_ids(active_ids);
}

/// 编码验证数据
fn encode_segment(uuid_buffer: &[u8], port: u16) -> [u8; 4] {
    let mut hasher = Md5::new();
    hasher.update(uuid_buffer);
    hasher.update(&port.to_be_bytes());
    let result = hasher.finalize();
    let off = ((port & 3) as usize) << 2;
    result[off..off + 4].try_into().unwrap()
}

/// 生成广播数据
fn udp_data(port: u16) -> [u8; 20] {
    let uuid = Uuid::new_v4();
    let uuid_buffer = uuid.as_bytes();
    let segment = encode_segment(uuid_buffer, port);
    let mut result = [0u8; 20];
    result[..16].copy_from_slice(uuid_buffer);
    result[16..].copy_from_slice(&segment);
    result
}

/// 验证广播数据
fn check_udp_data(data: &[u8], port: u16) -> bool {
    if data.len() != 20 {
        return false;
    }
    let uuid_buffer = &data[..16];
    let segment = encode_segment(uuid_buffer, port);
    data[16..20].eq(&segment)
}

/// 获取广播地址
fn get_broadcast(addr: Ifv4Addr) -> Ipv4Addr {
    if let Some(broadcast) = addr.broadcast {
        return broadcast;
    }
    let ip_u32 = addr.ip.to_bits();
    let mask_u32 = addr.netmask.to_bits();
    let network_addr = ip_u32 & mask_u32;
    let broadcast_u32 = network_addr | !mask_u32;
    Ipv4Addr::from(broadcast_u32)
}
