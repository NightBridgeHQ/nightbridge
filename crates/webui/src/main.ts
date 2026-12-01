import { mount } from "svelte";
import App from "./App.svelte";
import "./style.css";

// Svelte 5 components are functions: `new App(...)` throws and left the WebUI blank.
const app = mount(App, {
  target: document.getElementById("app") as HTMLElement
});

export default app;
