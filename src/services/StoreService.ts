import { StorageKey } from '../models';
import { getName } from '@tauri-apps/api/app';
import { appDataDir } from '@tauri-apps/api/path';
import { LazyStore } from '@tauri-apps/plugin-store';


/**
 * 存储服务类
 * 提供基于 Tauri Store 插件的数据持久化功能
 */
export class StoreService {
  /** 单例实例 */
  private static instance: StoreService;

  /** 存储实例 */
  private store?: LazyStore;

  /**
   * 私有构造函数
   * 防止外部直接实例化
   */
  private constructor() {
  }

  /**
   * 获取 StoreService 的单例实例
   * @returns StoreService 实例
   */
  public static getInstance(): StoreService {
    if (!StoreService.instance) {
      StoreService.instance = new StoreService();
    }
    return StoreService.instance;
  }

  /**
   * 获取存储实例
   * 如果实例不存在，则初始化一个新实例
   * @returns 存储实例或 null（如果在服务端环境）
   */
  private getStore = async () => {
    if (typeof window === 'undefined') {
      return null;
    }
    if (!this.store) {
      const appDataDirPath = await appDataDir();
      const appName = await getName();
      this.store = new LazyStore(`${appDataDirPath}/${appName}/store.bin`, { defaults: {}, autoSave: true });
    }
    return this.store;
  };

  /**
   * 设置键值对
   * @param key 存储键
   * @param value 要存储的值
   */
  public set = async <T>(key: StorageKey, value: T) => {
    const store = await this.getStore();
    await store?.set(key, value);
    await store?.save();
  };

  /**
   * 检查键是否存在
   * @param key 存储键
   * @returns 如果键存在则返回 true，否则返回 false
   */
  public exists = async (key: StorageKey) => {
    const store = await this.getStore();
    return await store?.has(key);
  }

  /**
   * 获取存储的值
   * @param key 存储键
   * @returns 存储的值，如果键不存在则返回 undefined
   */
  public get = async <T>(key: StorageKey) => {
    const store = await this.getStore();
    return await store?.get<T>(key);
  };

  /**
   * 尝试获取值，并根据结果执行不同的回调
   * @param key 存储键
   * @param sucess 成功回调，当值存在时执行
   * @param fail 失败回调，当值不存在时执行
   */
  public tryGet = async <T>(key: StorageKey, sucess?: (value: Awaited<T>) => Promise<void>, fail?: () => Promise<void>) => {
    const store = await this.getStore();
    let flag = await store?.has(key);
    if (flag) {
      let value = await store?.get<T>(key);
      if (value) {
        await sucess?.(value);
        return;
      }
    }
    await fail?.();
  };

  /**
   * 删除键值对
   * @param key 要删除的存储键
   */
  public delete = async (key: StorageKey) => {
    const store = await this.getStore();
    await store?.delete(key);
    await store?.save();
  };
}

/**
 * 导出存储服务的单例实例
 */
export const storeInstance = StoreService.getInstance();