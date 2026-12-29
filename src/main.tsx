import { createRoot } from "react-dom/client";
import { App } from "./app";
import { call, desktop, getState, native, setState } from "./lib/core";
import "./styles/app.css";

// The window passes theme and material before anything is drawn, so there is
// no flash of the wrong theme.
const first = (window as any).__EVERPANE__ ?? {};
const root = document.documentElement;
root.dataset.theme = first.theme === "light" ? "light" : "dark";
if (!first.mica) root.dataset.solid = "1";

const boot = call("boot").then((b) => {
  if (!first.theme && b.settings.theme) root.dataset.theme = b.settings.theme;
  setState({ settings: b.settings, options: b.options, study: b.study, unread: b.unread, about: { version: b.version, data_dir: b.data_dir, simulated: b.simulated, mica: !!first.mica } });
});
boot.catch(() => {}).then(() => {
  createRoot(document.getElementById("root")!).render(<App />);
  // Two frames later the first screen is really visible.
  requestAnimationFrame(() => requestAnimationFrame(() => {
    if (desktop) native<number>("ready").then((ms) => setState({ about: { ...getState().about, start_ms: ms } })).catch(() => {});
    call("mail.status").then((mail) => setState({ mail })).catch(() => {});
  }));
});
