import { useState, useEffect } from "preact/hooks";
import { Tabs, Form, Input, Button } from "antd";
import { message, lanInstance } from "./services";
import { useDeviceIds } from "./hooks"
import "./App.css";



function App() {
  const [activeTab, setActiveTab] = useState("lan");
  const [listening, setListening] = useState(false);

  const { deviceIds, startDeviceIds, stopDeviceIds } = useDeviceIds();

  useEffect(() => {
    if (activeTab === "lan") {
      lanInstance.start()
        .then(() => setListening(true))
        .catch((e) => message.error(String(e)));
      console.log("调用startDeviceIds");
      startDeviceIds();
    } else {
      lanInstance.stop()
        .then(() => setListening(false))
        .catch((e) => message.error(String(e)));
      stopDeviceIds();
    }
  }, [activeTab]);

  useEffect(() => {
    return () => {
      lanInstance.stop().catch(() => { });
      stopDeviceIds();
    };
  }, []);


  const start = async () => {
    try {
      await lanInstance.start();
      setListening(true);
      message.success("已开始监听");
    } catch (e) {
      message.error(String(e));
    }
  };

  const stop = async () => {
    try {
      await lanInstance.stop();
      setListening(false);
      message.success("已关闭监听");
    } catch (e) {
      message.error(String(e));
    }
  };

  const lanForm = (
    <Form layout="vertical">
      <Form.Item label="当前状态">
        <Input value={listening ? "已监听" : "未监听"} readOnly />
      </Form.Item>
      <Form.Item label="设备ID列表">
        <div style={{ maxHeight: 200, overflow: 'auto', border: '1px solid #eee', padding: 8 }}>
          {deviceIds.length === 0 ? (
            <span>暂无</span>
          ) : (
            <ul style={{ margin: 0, paddingLeft: 16 }}>
              {deviceIds.map((id) => (
                <li key={id}>{id}</li>
              ))}
            </ul>
          )}
        </div>
      </Form.Item>
      <Form.Item>
        <Button type="primary" onClick={start} disabled={listening} style={{ marginRight: 8 }}>开始监听</Button>
        <Button danger onClick={stop} disabled={!listening}>关闭监听</Button>
      </Form.Item>
    </Form>
  );

  return (
    <main class="container">
      <Tabs
        activeKey={activeTab}
        onChange={(k: string) => setActiveTab(k)}
        items={[
          { key: "lan", label: "局域网使用", children: lanForm },
          {
            key: "remote", label: "远程服务游玩", children: (
              <Form layout="vertical">
                <Form.Item label="状态">
                  <Input disabled placeholder="暂未实现" />
                </Form.Item>
              </Form>
            )
          },
        ]}
      />
    </main>
  );
}

export default App;
