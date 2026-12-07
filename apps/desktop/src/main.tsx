import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App";
import { applyDocumentLocale, DEFAULT_LOCALE } from "./i18n";
import "./styles.css";

// The first paint already carries the catalogue's language and direction.
applyDocumentLocale(DEFAULT_LOCALE);

const root = document.getElementById("root");
if (!root) throw new Error("root element missing");

createRoot(root).render(
  <StrictMode>
    <App />
  </StrictMode>
);
