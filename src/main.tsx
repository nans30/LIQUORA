import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "@/styles/index.css";
import { App } from "@/App";
import { InkOverlayApp } from "@/features/overlay/InkOverlayApp";

const isOverlayView =
  typeof window !== "undefined" &&
  new URLSearchParams(window.location.search).get("view") === "overlay";

createRoot(document.getElementById("root")!).render(
  <StrictMode>{isOverlayView ? <InkOverlayApp /> : <App />}</StrictMode>,
);
