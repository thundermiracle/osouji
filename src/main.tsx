import { isTauri } from "@tauri-apps/api/core";
import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import "./App.css";

async function start() {
  // `pnpm dev` in a plain browser has no Rust side, so stand in for it with demo data.
  if (import.meta.env.DEV && !isTauri()) {
    const { installBrowserMock } = await import("./backend/mock");
    installBrowserMock();
  }
  ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
    <React.StrictMode>
      <App />
    </React.StrictMode>,
  );
}

void start();
