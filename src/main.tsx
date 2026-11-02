import { createRoot } from "react-dom/client";
import { getCurrentWindow } from "@tauri-apps/api/window";

import { App } from "./App";
import "./styles.css";

let label = "popover";
try {
  label = getCurrentWindow().label;
} catch {
  label = "popover";
}

document.body.dataset.window = label;

const root = document.getElementById("root");
if (root) {
  createRoot(root).render(<App label={label} />);
}
