import { render } from "preact";
import App from "./App";
import { ThemeConfig } from "./components";
import "antd/dist/reset.css";

render(
  <ThemeConfig>
    <App />
  </ThemeConfig>,
  document.getElementById("root")!
);
