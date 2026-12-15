import { mount } from "svelte";
import "$lib/styles/base.css";
import Settings from "./Settings.svelte";

// Outside Tauri (plain browser), use fake data so the UI can be previewed.
if (!("__TAURI_INTERNALS__" in window)) await import("$lib/mock");

export default mount(Settings, { target: document.getElementById("app")! });
