import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import { Toaster } from "sonner";
import { StoreProvider } from "./StoreContext";
import { LogProvider } from "./LogContext";
import { ErrorProvider } from "./ErrorContext";
import { DialogProvider } from "./DialogContext";
import "./i18next";
import { PlatformProvider } from "./PlatformContext";
import "./styles.css";

type State = { error: Error | null };
class RuntimeErrorBoundary extends React.Component<React.PropsWithChildren, State> {
  state: State = { error: null };

  static getDerivedStateFromError(error: Error): State {
    return { error };
  }

  componentDidCatch(error: Error, info: React.ErrorInfo) {
    console.error("DroidLoader React render error:", error, info.componentStack);
  }

  render() {
    if (this.state.error) {
      return (
        <main style={{ padding: 20, color: "#fff", background: "#171717", minHeight: "100vh", fontFamily: "sans-serif", overflowWrap: "anywhere" }}>
          <h2>DroidLoader UI crashed</h2>
          <p>The diagnostic below should help identify the Android runtime problem.</p>
          <pre style={{ whiteSpace: "pre-wrap", color: "#ffb4b4" }}>{String(this.state.error.stack || this.state.error.message)}</pre>
          <button onClick={() => this.setState({ error: null })}>Try rendering again</button>
        </main>
      );
    }
    return this.props.children;
  }
}

const root = document.getElementById("root");
if (root) {
  window.addEventListener("error", (event) => {
    console.error("DroidLoader window error:", event.message, event.error);
  });
  window.addEventListener("unhandledrejection", (event) => {
    console.error("DroidLoader unhandled promise rejection:", event.reason);
  });

  ReactDOM.createRoot(root).render(
    <React.StrictMode>
      <RuntimeErrorBoundary>
        <PlatformProvider>
          <StoreProvider>
            <ErrorProvider>
              <DialogProvider>
                <LogProvider>
                  <App />
                </LogProvider>
              </DialogProvider>
            </ErrorProvider>
          </StoreProvider>
        </PlatformProvider>
      </RuntimeErrorBoundary>
      <Toaster richColors expand />
    </React.StrictMode>,
  );
}
