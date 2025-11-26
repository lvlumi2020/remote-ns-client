
import { lanStart, lanStop } from "../rust-comms"

/**
 * 对象服务
 * 提供各种对象类型的增删改查功能
 */
export class LanService {
    private static instance: LanService;

    private constructor() {
    }

    /**
     * 获取单例实例
     */
    public static getInstance(): LanService {
        if (!LanService.instance) {
            LanService.instance = new LanService();
        }
        return LanService.instance;
    }

    public async start() {
        await lanStart();
    }

    public async stop() {
        await lanStop();
    }
}


export const lanInstance = LanService.getInstance();
