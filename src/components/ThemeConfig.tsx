"use client";

import { ConfigProvider, theme, message, Modal } from 'antd';
import zhCN from 'antd/locale/zh_CN';
import { useEffect, useState } from 'preact/hooks';
import type { ComponentChildren } from 'preact';
import { globalInstances } from '../services';

interface ThemeConfigProps {
    children: ComponentChildren
}


const ThemeConfig = ({ children }: ThemeConfigProps) => {

    const [messageInstance, messageContextHolder] = message.useMessage();
    const [modalInstance, modalContextHolder] = Modal.useModal();
    const [isDarkTheme, setIsDarkTheme] = useState<boolean>(false)
    const [backgroundColor, setBackgroundColor] = useState<string | undefined>(undefined);

    // 将实例注册到全局服务
    useEffect(() => {
        globalInstances.message = messageInstance;
        globalInstances.modal = modalInstance;
    }, [messageInstance, modalInstance]);


    useEffect(() => {
        const darkModeQuery = window.matchMedia('(prefers-color-scheme: dark)');
        setIsDarkTheme(darkModeQuery.matches);
        const handler = (e: MediaQueryListEvent) => setIsDarkTheme(e.matches);
        darkModeQuery.addEventListener('change', handler);
        return () => darkModeQuery.removeEventListener('change', handler);
    }, [])

    useEffect(() => {
        setBackgroundColor(isDarkTheme ? "#000000" : "#ffffff");
    }, [isDarkTheme])

    return (
        <ConfigProvider
            locale={zhCN}
            theme={{
                algorithm: isDarkTheme ? theme.darkAlgorithm : theme.defaultAlgorithm,
                token: {
                    fontFamily: 'Courier New'
                },
                components: {
                    Form: {
                    },
                    Layout: {
                        triggerBg: backgroundColor,
                        siderBg: backgroundColor,
                        lightSiderBg: backgroundColor,
                        lightTriggerBg: backgroundColor,
                        headerBg: backgroundColor,
                    }
                }
            }}
        >
            {messageContextHolder}
            {modalContextHolder}
            {children}
        </ConfigProvider>
    )
}

export default ThemeConfig;
