export enum EventName {
  DeviceIds = "device_ids",
}

/**
 * 检查是否在Tauri环境中运行
 * @returns 
 */
const isTauriEnvironment = () => {
  return typeof window !== "undefined" && (window as any).__TAURI__ !== undefined;
};

/**
 * 设备ID列表
 * @param func 
 * @returns 
 */
export const DeviceIdsEventListener = async (func: (ids: number[]) => void) => {
  console.log(`开始监听设备ID事件: ${EventName.DeviceIds}`);
  
  // 检查是否在Tauri环境中运行
  if (!isTauriEnvironment()) {
    console.warn(`当前不在Tauri环境中运行，无法监听设备ID事件`);
    return () => {};
  }
  
  // 使用Tauri的全局对象来监听事件
  const tauri = (window as any).__TAURI__;
  if (tauri && tauri.event) {
    return await tauri.event.listen<number[]>(EventName.DeviceIds, (event: any) => {
      console.log(`接收到设备ID事件:`, event.payload);
      func(event.payload);
    });
  } else {
    console.error(`Tauri event API not available`);
    return () => {};
  }
};