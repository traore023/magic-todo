import { mount } from "svelte";
import "$lib/styles/base.css";
import Panel from "./Panel.svelte";

// Outside Tauri (plain browser), use fake data so the UI can be previewed.
if (!("__TAURI_INTERNALS__" in window)) await import("$lib/mock");

export default mount(Panel, { target: document.getElementById("app")! });
