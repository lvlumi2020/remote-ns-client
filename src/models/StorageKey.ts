/**
 * 存储键名常量
 */
export const storageKey = {
    CURRENT_SRT_URL: 'CURRENT_SRT_URL',
    SRT_URL_LIST: 'SRT_URL_LIST',
} as const;

// 类型定义
export type StorageKey = (typeof storageKey)[keyof typeof storageKey];
