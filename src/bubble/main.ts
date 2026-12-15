import { mount } from "svelte";
import "$lib/styles/base.css";
import Bubble from "./Bubble.svelte";

// Outside Tauri (plain browser), use fake data so the UI can be previewed.
if (!("__TAURI_INTERNALS__" in window)) await import("$lib/mock");

export default mount(Bubble, { target: document.getElementById("app")! });
