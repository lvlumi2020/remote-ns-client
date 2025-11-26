import { invoke } from "@tauri-apps/api/core";

export enum CallingCommand {
    LAN_START = "lan_start",
    LAN_STOP = "lan_stop",
    GetTypeId = "get_type_id",
    GetData = "get_data",
    AddData = "add_data",
    EditData = "edit_data",
    RemoveData = "remove_data",
    ClearData = "clear_data",
    GetDatas = "get_datas",
}

export interface ObjectItem {
    id: string;
    json: string;
}

export async function lanStart(): Promise<void> {
    await invoke(CallingCommand.LAN_START);
}

export async function lanStop(): Promise<void> {
    await invoke(CallingCommand.LAN_STOP);
}

/**
 * 获取对象类型ID
 * @param key 
 * @returns 
 */
export const getTypeId = async (key: string): Promise<number> => {
    const idStr = await invoke<string>(CallingCommand.GetTypeId, { key });
    return Number(idStr);
};

/** 获取数据 */
export const getData = async (id: number): Promise<string | null> => {
    return await invoke<string | null>(CallingCommand.GetData, { id: id.toString() });
};

/** 添加数据 */
export const addData = async (typeId: number, data: string): Promise<number> => {
    const idStr = await invoke<string>(CallingCommand.AddData, {
        typeId: typeId.toString(),
        data,
    });
    return Number(idStr);
};

/** 修改数据 */
export const editData = async (id: number, data: string): Promise<void> => {
    return await invoke<void>(CallingCommand.EditData, { id: id.toString(), data });
};

/** 删除数据 */
export const removeData = async (id: number): Promise<void> => {
    return await invoke<void>(CallingCommand.RemoveData, { id: id.toString() });
};

/** 批量删除数据（根据类型ID） */
export const clearData = async (typeId: number): Promise<void> => {
    return await invoke<void>(CallingCommand.ClearData, {
        typeId: typeId.toString(),
    });
};

/** 获取指定类型的所有数据 */
export const getDatas = async (typeId: number): Promise<ObjectItem[]> => {
    return await invoke<ObjectItem[]>(CallingCommand.GetDatas, {
        typeId: typeId.toString(),
    });
};