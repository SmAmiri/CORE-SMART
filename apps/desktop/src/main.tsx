import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App";
import { applyDocumentLocale, DEFAULT_LOCALE } from "./i18n";
import { applyTheme, readSavedTheme } from "./theme";
import "./styles.css";

// The first paint already carries the catalogue's language and direction.
applyDocumentLocale(DEFAULT_LOCALE);
// The first paint also carries a saved theme; with no saved choice the
// stylesheet's prefers-color-scheme rule follows the OS on its own.
applyTheme(readSavedTheme(window.localStorage), document.documentElement);

const root = document.getElementById("root");
if (!root) throw new Error("root element missing");

createRoot(root).render(
  <StrictMode>
    <App />
  </StrictMode>
);
