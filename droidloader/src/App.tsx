import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type RuntimeInfo = {
  platform: string;
  version: string;
  usbHostAvailable: boolean;
};

type UsbDevice = {
  deviceName: string;
  vendorId: number;
  productId: number;
  deviceClass: number;
  deviceSubclass: number;
  deviceProtocol: number;
  manufacturerName: string | null;
  productName: string | null;
};

export default function App() {
  const [runtime, setRuntime] = useState<RuntimeInfo | null>(null);
  const [devices, setDevices] = useState<UsbDevice[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [isRefreshing, setIsRefreshing] = useState(false);

  async function refreshDevices() {
    setIsRefreshing(true);
    setError(null);
    try {
      const connected = await invoke<UsbDevice[]>("list_usb_devices");
      setDevices(connected);
    } catch (reason) {
      setError(String(reason));
    } finally {
      setIsRefreshing(false);
    }
  }

  useEffect(() => {
    invoke<RuntimeInfo>("get_runtime_info")
      .then(setRuntime)
      .catch((reason) => setError(String(reason)));
    void refreshDevices();
  }, []);

  return (
    <main className="shell">
      <header className="topbar">
        <div className="brand-mark">D</div>
        <div>
          <p className="eyebrow">ANDROID → iPHONE</p>
          <h1>DroidLoader</h1>
        </div>
        <span className="version">0.2.0-dev</span>
      </header>

      <section className="hero">
        <p className="eyebrow">DEVICE CONNECTION</p>
        <h2>Connect your iPhone</h2>
        <p className="muted">
          Connect your iPhone to this Android device with a USB cable. DroidLoader
          can now enumerate USB devices connected to the Android host.
        </p>
        <div className="connection-card">
          <div className="status-dot" />
          <div>
            <strong>{runtime ? "DroidLoader is running" : "Starting DroidLoader…"}</strong>
            <p>{runtime ? "Platform: " + runtime.platform : "Checking app runtime"}</p>
          </div>
        </div>
      </section>

      <section className="device-panel">
        <div className="section-heading">
          <h3>Connected USB devices</h3>
          <button className="refresh-button" onClick={() => void refreshDevices()} disabled={isRefreshing}>
            {isRefreshing ? "Scanning…" : "Refresh"}
          </button>
        </div>

        {devices.length === 0 ? (
          <div className="empty-state">
            <div className="phone-icon">▯</div>
            <strong>No USB devices found</strong>
            <p>
              Connect a USB device and tap Refresh. This milestone only reads USB
              descriptors; device permission and iPhone communication come later.
            </p>
          </div>
        ) : (
          <div className="usb-device-list">
            {devices.map((device) => (
              <article className="usb-device" key={device.deviceName}>
                <div className="usb-device-heading">
                  <strong>{device.productName || device.manufacturerName || "USB device"}</strong>
                  <span>{device.deviceName}</span>
                </div>
                <p>
                  VID {device.vendorId.toString(16).padStart(4, "0").toUpperCase()}
                  {" · "}
                  PID {device.productId.toString(16).padStart(4, "0").toUpperCase()}
                </p>
                <p className="usb-device-meta">
                  Class {device.deviceClass} · Subclass {device.deviceSubclass} · Protocol {device.deviceProtocol}
                </p>
              </article>
            ))}
          </div>
        )}

        {error && <p className="error">USB scan error: {error}</p>}
      </section>

      <footer>
        <span>DroidLoader · Experimental</span>
        <span>{runtime?.version ?? "Loading…"}</span>
      </footer>
    </main>
  );
}
