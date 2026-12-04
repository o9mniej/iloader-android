import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
type RuntimeInfo = { platform: string; version: string; usbHostAvailable: boolean };
export default function App() {
  const [runtime, setRuntime] = useState<RuntimeInfo | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => { invoke<RuntimeInfo>("get_runtime_info").then(setRuntime).catch((reason) => setError(String(reason))); }, []);
  return <main className="shell">
    <header className="topbar"><div className="brand-mark">D</div><div><p className="eyebrow">ANDROID → iPHONE</p><h1>DroidLoader</h1></div><span className="version">0.1.0-dev</span></header>
    <section className="hero"><p className="eyebrow">DEVICE CONNECTION</p><h2>Connect your iPhone</h2>
      <p className="muted">Connect your iPhone to this Android device with a USB cable. Device discovery is the first milestone.</p>
      <div className="connection-card"><div className="status-dot" /><div><strong>{runtime ? "DroidLoader is running" : "Starting DroidLoader…"}</strong><p>{runtime ? "Platform: " + runtime.platform : "Checking app runtime"}</p></div></div>
    </section>
    <section className="device-panel"><div className="section-heading"><h3>Connected devices</h3><span className="pill">MILESTONE 0.1.0</span></div>
      <div className="empty-state"><div className="phone-icon">▯</div><strong>No iPhone detected yet</strong>
        <p>USB host discovery is being implemented. This build verifies the Android app and its Rust bridge; it does not claim to detect or communicate with an iPhone yet.</p>
      </div>{error && <p className="error">Runtime error: {error}</p>}
    </section><footer><span>DroidLoader · Experimental</span><span>{runtime?.version ?? "Loading…"}</span></footer>
  </main>;
}