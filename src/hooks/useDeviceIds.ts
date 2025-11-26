import { DeviceIdsEventListener } from "../rust-comms";

import { useState, useCallback } from "preact/hooks";

const listeners: Promise<() => void>[] = [];
const useDeviceIds = () => {
    const [deviceIds, setDeviceIds] = useState<number[]>([]);

    const startDeviceIds = useCallback(async () => {
        listeners.push(DeviceIdsEventListener(setDeviceIds));
    }, []);

    const stopDeviceIds = useCallback(async () => {
        for (const listener of listeners) {
            const unlisten = await listener;
            unlisten();
        }
        listeners.length = 0;
    }, []);

    return {
        deviceIds,
        startDeviceIds,
        stopDeviceIds,
    };
}



export default useDeviceIds;