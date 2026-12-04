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

type UsbEndpoint = {
  address: number;
  direction: "IN" | "OUT";
  endpointType: string;
  attributes: number;
  maxPacketSize: number;
  interval: number;
};

type UsbInterface = {
  id: number;
  alternateSetting: number;
  interfaceClass: number;
  interfaceSubclass: number;
  interfaceProtocol: number;
  endpoints: UsbEndpoint[];
};

type UsbDeviceInspection = {
  deviceName: string;
  permissionGranted: boolean;
  connectionOpened: boolean;
  interfaceCount: number;
  interfaces: UsbInterface[];
};

export default function App() {
  const [runtime, setRuntime] = useState<RuntimeInfo | null>(null);
  const [devices, setDevices] = useState<UsbDevice[]>([]);
  const [inspections, setInspections] = useState<Record<string, UsbDeviceInspection>>({});
  const [inspecting, setInspecting] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [isRefreshing, setIsRefreshing] = useState(false);

  async function refreshDevices() {
    setIsRefreshing(true);
    setError(null);
    try {
      const connected = await invoke<UsbDevice[]>("list_usb_devices");
      setDevices(connected);
      setInspections({});
    } catch (reason) {
      setError(String(reason));
    } finally {
      setIsRefreshing(false);
    }
  }

  async function inspectDevice(device: UsbDevice) {
    setInspecting(device.deviceName);
    setError(null);
    try {
      const result = await invoke<UsbDeviceInspection>("inspect_usb_device", {
        deviceName: device.deviceName,
      });
      setInspections((current) => ({ ...current, [device.deviceName]: result }));
    } catch (reason) {
      setError(String(reason));
    } finally {
      setInspecting(null);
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
        <span className="version">0.3.0-dev</span>
      </header>

      <section className="hero">
        <p className="eyebrow">DEVICE CONNECTION</p>
        <h2>Connect your iPhone</h2>
        <p className="muted">
          DroidLoader can detect USB devices, request access, and inspect the
          descriptors exposed by Android's USB Host API.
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
            <p>Connect a USB device and tap Refresh.</p>
          </div>
        ) : (
          <div className="usb-device-list">
            {devices.map((device) => {
              const inspection = inspections[device.deviceName];
              return (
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
                  <button
                    className="refresh-button"
                    onClick={() => void inspectDevice(device)}
                    disabled={inspecting !== null}
                  >
                    {inspecting === device.deviceName ? "Waiting for USB permission…" : "Request access & inspect"}
                  </button>

                  {inspection && (
                    <div className="inspection-result">
                      <p><strong>USB permission:</strong> {inspection.permissionGranted ? "Granted" : "Not granted"}</p>
                      <p><strong>Connection opened:</strong> {inspection.connectionOpened ? "Yes" : "No"}</p>
                      <p><strong>Interfaces:</strong> {inspection.interfaceCount}</p>
                      {inspection.interfaces.map((usbInterface) => (
                        <div className="usb-interface" key={usbInterface.id + ":" + usbInterface.alternateSetting}>
                          <p>
                            <strong>Interface {usbInterface.id}</strong>
                            {" · "}Class {usbInterface.interfaceClass}
                            {" · "}Subclass {usbInterface.interfaceSubclass}
                            {" · "}Protocol {usbInterface.interfaceProtocol}
                          </p>
                          <p className="usb-device-meta">Alternate setting {usbInterface.alternateSetting}</p>
                          {usbInterface.endpoints.map((endpoint, index) => (
                            <p className="usb-device-meta" key={index}>
                              Endpoint 0x{(endpoint.address & 0xff).toString(16).padStart(2, "0").toUpperCase()}
                              {" · "}{endpoint.direction}
                              {" · "}{endpoint.endpointType}
                              {" · "}Max packet {endpoint.maxPacketSize}
                            </p>
                          ))}
                        </div>
                      ))}
                    </div>
                  )}
                </article>
              );
            })}
          </div>
        )}

        {error && <p className="error">USB error: {error}</p>}
      </section>

      <footer>
        <span>DroidLoader · Experimental</span>
        <span>{runtime?.version ?? "Loading…"}</span>
      </footer>
    </main>
  );
}
