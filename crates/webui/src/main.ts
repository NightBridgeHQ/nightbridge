import { mount } from "svelte";
// Brand fonts, bundled (OFL-1.1) so the daemon and desktop app serve them from
// /assets with no third-party requests. Latin subset, weights the UI uses.
import "@fontsource/ibm-plex-sans/latin-400.css";
import "@fontsource/ibm-plex-sans/latin-600.css";
import "@fontsource/ibm-plex-sans/latin-700.css";
import "@fontsource/ibm-plex-mono/latin-400.css";
import App from "./App.svelte";
import "./style.css";

// Svelte 5 components are functions: `new App(...)` throws and left the WebUI blank.
const app = mount(App, {
  target: document.getElementById("app") as HTMLElement
});

export default app;
