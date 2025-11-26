import { ObjectKey } from "../models";
import { addData, clearData, editData, getData, getDatas, getTypeId, removeData } from "../rust-comms";

/**
 * 对象服务
 * 提供各种对象类型的增删改查功能
 */
export class ObjectService {
    private static instance: ObjectService;

    private constructor() {
    }

    /**
     * 获取单例实例
     */
    public static getInstance(): ObjectService {
        if (!ObjectService.instance) {
            ObjectService.instance = new ObjectService();
        }
        return ObjectService.instance;
    }

    public async init() {
        // this.labelType = await ObjectData.create<LabelType>(ObjectKey.LabelType);
        // this.label = await ObjectData.create<Label>(ObjectKey.Label);
        // this.yoloTrain = await ObjectData.create<YoloTrain>(ObjectKey.YoloTrain);
        // this.yoloExport = await ObjectData.create<YoloExport>(ObjectKey.YoloExport);
    }
}

export class ObjectData<T extends { id: number }> {

    private id: number = 0;

    public constructor(id: number) {
        this.id = id;
    }

    public async get(id: number) {
        const json = await getData(id);
        if (json) {
            let t = JSON.parse(json);
            return { id, ...t } as T;
        }
        return undefined;
    }

    public async getList() {
        if (this.id) {
            const items = await getDatas(this.id);
            return items.map(({ id, json }) => {
                let t = JSON.parse(json);
                return { id: Number(id), ...t } as T;
            });
        }
        return [];
    }

    public async getFirst() {
        const list = await this.getList();
        if (list.length) {
            return list[0];
        }
        return undefined;
    }

    public async set(data: T) {
        if (data.id) {
            await this.edit(data);
        }
        else {
            data.id = await this.add(data);
        }
    }

    public async add(data: T) {
        let { id, ...item } = data;
        return await addData(this.id, JSON.stringify(item));
    }

    public async edit(data: T) {
        let { id, ...item } = data;
        return await editData(id, JSON.stringify(item));
    }

    public async remove(id: number) {
        return await removeData(id);
    }

    public async clear() {
        if (this.id)
            await clearData(this.id);
    }

    public static async create<T extends { id: number }>(key: ObjectKey) {
        const id = await getTypeId(key);
        return new ObjectData<T>(id);
    }
}

export const objectInstance = ObjectService.getInstance();