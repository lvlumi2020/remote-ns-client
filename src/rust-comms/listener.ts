import { listen } from "@tauri-apps/api/event";

export enum EventName {
  DeviceIds = "device-ids",
}

/**
 * 设备ID列表
 * @param func 
 * @returns 
 */
export const DeviceIdsEventListener = async (func: (ids: number[]) => void) => {
  return await listen<number[]>(EventName.DeviceIds, (event) => {
    func(event.payload);
  });
};