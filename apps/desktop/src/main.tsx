import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App";
import { DEFAULT_LOCALE, textDirection } from "./i18n";
import "./styles.css";

document.documentElement.lang = DEFAULT_LOCALE;
document.documentElement.dir = textDirection(DEFAULT_LOCALE);

const root = document.getElementById("root");
if (!root) throw new Error("root element missing");

createRoot(root).render(
  <StrictMode>
    <App />
  </StrictMode>
);
