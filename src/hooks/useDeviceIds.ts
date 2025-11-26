import { DeviceIdsEventListener } from "../rust-comms";

import { useState, useCallback, useEffect } from "preact/hooks";

const listeners: Promise<() => void>[] = [];

interface DeviceInfo {
  id: number;
  lastSeen: number;
}

const useDeviceIds = () => {
    const [devices, setDevices] = useState<DeviceInfo[]>([]);

    // 过滤出5秒内在线的设备
    const onlineDevices = devices.filter(device => Date.now() - device.lastSeen < 5000);
    const deviceIds = onlineDevices.map(device => device.id);

    const updateDevice = useCallback((id: number) => {
        setDevices(prevDevices => {
            const existingDeviceIndex = prevDevices.findIndex(device => device.id === id);
            if (existingDeviceIndex !== -1) {
                // 更新现有设备的lastSeen时间
                const newDevices = [...prevDevices];
                newDevices[existingDeviceIndex] = { ...newDevices[existingDeviceIndex], lastSeen: Date.now() };
                return newDevices;
            } else {
                // 添加新设备
                return [...prevDevices, { id, lastSeen: Date.now() }];
            }
        });
    }, []);

    const handleDeviceIds = useCallback((ids: number[]) => {
        // 更新所有接收到的设备的lastSeen时间
        ids.forEach(id => updateDevice(id));
    }, [updateDevice]);

    const startDeviceIds = useCallback(async () => {
        const unsubscribe = await DeviceIdsEventListener(handleDeviceIds);
        listeners.push(Promise.resolve(unsubscribe));
    }, [handleDeviceIds]);

    const stopDeviceIds = useCallback(async () => {
        for (const listener of listeners) {
            const unlisten = await listener;
            unlisten();
        }
        listeners.length = 0;
    }, []);

    // 每秒清理一次过期设备
    useEffect(() => {
        const interval = setInterval(() => {
            setDevices(prevDevices => prevDevices.filter(device => Date.now() - device.lastSeen < 5000));
        }, 1000);

        return () => clearInterval(interval);
    }, []);

    return {
        deviceIds,
        startDeviceIds,
        stopDeviceIds,
    };
}


export default useDeviceIds;