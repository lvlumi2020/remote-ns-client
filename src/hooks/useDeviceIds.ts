import { DeviceIdsEventListener } from "../rust-comms";

import { useState, useCallback, useEffect } from "preact/hooks";

interface DeviceInfo {
  id: number;
  lastSeen: number;
}

const listeners: Promise<() => void>[] = [];
const DEVICE_TIMEOUT = 5000; // 设备有效期5秒

const useDeviceIds = () => {
  const [deviceMap, setDeviceMap] = useState<Map<number, DeviceInfo>>(new Map());

  // 清理过期设备的定时器
  useEffect(() => {
    const interval = setInterval(() => {
      const now = Date.now();
      setDeviceMap((prevMap) => {
        const newMap = new Map(prevMap);
        for (const [id, info] of newMap.entries()) {
          if (now - info.lastSeen > DEVICE_TIMEOUT) {
            newMap.delete(id);
          }
        }
        return newMap;
      });
    }, 1000); // 每秒检查一次过期设备

    return () => clearInterval(interval);
  }, []);

  const startDeviceIds = useCallback(async () => {
    console.log("开始监听设备ID");
    const unlisten = await DeviceIdsEventListener((ids) => {
      console.log("收到设备ID列表:", ids);
      const now = Date.now();
      setDeviceMap((prevMap) => {
        const newMap = new Map(prevMap);
        // 更新或添加设备
        ids.forEach((id) => {
          newMap.set(id, { id, lastSeen: now });
        });
        console.log("当前设备列表:", Array.from(newMap.values()));
        return newMap;
      });
    });
    listeners.push(unlisten);
  }, []);

  const stopDeviceIds = useCallback(async () => {
    for (const listener of listeners) {
      const unlisten = await listener;
      unlisten();
    }
    listeners.length = 0;
    setDeviceMap(new Map()); // 清空设备列表
  }, []);

  // 转换为数组返回
  const deviceIds = Array.from(deviceMap.values()).map((info) => info.id);

  return {
    deviceIds,
    startDeviceIds,
    stopDeviceIds,
  };
}


export default useDeviceIds;