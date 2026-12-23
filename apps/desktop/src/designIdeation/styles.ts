/**
 * Page-local styles for the design ideation screen (TODO(base): move shared
 * pieces, such as the step bar, next-work bar and note box, to the shared
 * component stylesheet when section 7 components land). Colours come from the
 * app's shared theme tokens in styles.css and follow light/dark automatically.
 */

export const DESIGN_IDEATION_CSS = `
.design-ideation {
  min-height: 100vh;
  background: var(--paper);
  color: var(--ink);
  font-family: var(--font-fa, Vazirmatn, Tahoma, sans-serif);
  font-size: 14px;
  line-height: 1.8;
  padding-bottom: 16px;
}
.design-ideation *,
.design-ideation *::before,
.design-ideation *::after {
  box-sizing: border-box;
}
.design-ideation h1 {
  font-size: 17px;
  margin: 0;
  margin-inline-end: auto;
  color: var(--ivy);
}
.design-ideation h1 small {
  color: var(--mute);
  font-weight: 400;
  font-size: 12px;
  display: block;
}
.design-ideation h3 {
  margin: 10px 0 6px;
  color: var(--ivy);
  font-size: 15px;
}
.di-header {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  align-items: center;
  padding: 12px 20px;
}
.di-g {
  margin: 0 0 8px;
  color: var(--mute);
}
.di-btn {
  min-height: 40px;
  padding: 0 16px;
  border-radius: 20px;
  border: 1px solid var(--ivy);
  background: var(--card);
  color: var(--ivy);
  cursor: pointer;
  display: inline-flex;
  align-items: center;
  justify-content: center;
}
.di-btn-pri {
  background: var(--ivy);
  color: var(--on-ivy);
}
.di-btn-danger {
  background: var(--err);
  border-color: var(--err);
  color: #fff;
}
.di-btn-sm {
  min-height: 32px;
  padding: 0 12px;
}
.di-all {
  display: inline-flex;
  align-items: center;
  gap: 4px;
}
.di-steps {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  padding: 0 20px 6px;
}
.di-step {
  border: 1px solid var(--line);
  background: var(--card);
  color: var(--ink);
  border-radius: 18px;
  padding: 2px 12px;
  cursor: pointer;
}
.di-step-cur {
  background: var(--ivy);
  color: var(--on-ivy);
  border-color: var(--ivy);
}
.di-step-lock {
  opacity: 0.5;
}
.di-next {
  margin: 0 20px 10px;
  padding: 6px 12px;
  background: #fff1e0;
  border-radius: 10px;
  color: #9a4d06;
  display: flex;
  gap: 10px;
  align-items: center;
  flex-wrap: wrap;
}
.di-next .di-btn {
  min-height: 30px;
  padding: 0 12px;
}
.di-wrap {
  padding: 0 20px 16px;
}
.di-card {
  background: var(--card);
  color: var(--ink);
  border: 1px solid var(--line);
  border-radius: 16px;
  padding: 14px;
  margin-bottom: 12px;
}
.di-main {
  display: grid;
  grid-template-columns: 360px minmax(0, 1fr);
  grid-template-areas: "panel canvas";
  gap: 16px;
  align-items: start;
}
.di-panel {
  grid-area: panel;
  align-self: start;
}
.di-canvas-card {
  grid-area: canvas;
  overflow: auto;
  max-width: 100%;
}
.di-scroll {
  overflow: auto;
  max-width: 100%;
}
.di-stage {
  position: relative;
  width: 860px;
  margin: auto;
}
.di-stage svg {
  position: absolute;
  inset: 0;
  pointer-events: none;
}
.di-node {
  position: absolute;
  transform: translate(-50%, -50%);
  width: 150px;
  min-height: 44px;
  padding: 4px 8px;
  border: 2px solid var(--bud);
  border-radius: 22px;
  background: var(--card);
  color: var(--ink);
  cursor: pointer;
  line-height: 1.5;
  text-align: center;
}
.di-node small {
  display: block;
  font-size: 11px;
  color: var(--mute);
}
.di-core {
  width: 230px;
  height: 100px;
  border-radius: 50px;
  background: var(--ivy);
  color: var(--on-ivy);
  border: 0;
}
.di-core small {
  color: #e4efd9;
}
.di-info {
  border-color: #8fb3c9;
  background: #eef5f9;
  color: #1f2a24;
}
.di-sh {
  border-color: #9a4d06;
  background: #fff1e0;
  color: #1f2a24;
}
.di-sel {
  outline: 3px solid #9a4d06;
  outline-offset: 1px;
}
.di-field {
  display: block;
  margin-bottom: 6px;
}
.design-ideation input:not([type="checkbox"]),
.design-ideation textarea,
.design-ideation select {
  width: 100%;
  border: 1px solid var(--line);
  border-radius: 10px;
  padding: 6px 8px;
  margin-bottom: 6px;
  background: var(--card);
  color: var(--ink);
}
.design-ideation textarea {
  min-height: 80px;
}
.design-ideation input[readonly] {
  opacity: 0.85;
  background: var(--paper);
}
.di-chip {
  border: 1px dashed var(--ivy);
  background: var(--card);
  color: var(--ink);
  border-radius: 16px;
  padding: 0 10px;
  margin: 2px;
  cursor: pointer;
  font-size: 13px;
  text-align: right;
}
.di-chip:hover,
.di-chip-on {
  background: #e6f0d4;
}
.di-chip-fill {
  background: var(--ivy);
  color: var(--on-ivy);
  border-style: solid;
}
.di-chip-fill:hover {
  background: var(--ivy);
}
.di-chips {
  display: flex;
  flex-wrap: wrap;
  gap: 2px;
  margin-bottom: 6px;
}
.di-cap-row {
  margin-bottom: 6px;
}
.di-chk {
  display: flex;
  align-items: flex-start;
  gap: 6px;
  margin-bottom: 4px;
}
.di-var {
  border: 2px solid var(--bud);
  border-radius: 14px;
  padding: 8px;
  margin-bottom: 8px;
}
.di-shared-note {
  color: #9a4d06;
  margin: 0 0 6px;
}
.di-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  align-items: center;
}
.di-muted {
  color: var(--mute);
}
.di-soon {
  margin: 6px 0 0;
}
.di-open-line {
  margin: 0;
}
.di-error {
  margin: 0 20px 10px;
  padding: 8px 12px;
  border: 1px solid var(--err);
  border-radius: 10px;
  background: var(--err-bg);
  color: var(--err);
  display: flex;
  gap: 10px;
  align-items: center;
  justify-content: space-between;
}
.di-table {
  border-collapse: collapse;
  width: 100%;
  min-width: 560px;
}
.di-table th,
.di-table td {
  border: 1px solid var(--line);
  padding: 4px;
  text-align: right;
  vertical-align: top;
}
.di-table td input {
  margin: 0;
}
.di-over {
  position: fixed;
  inset: 0;
  background: rgba(0, 0, 0, 0.45);
  padding: 24px;
  overflow: auto;
  z-index: 50;
  display: flex;
  align-items: flex-start;
  justify-content: center;
}
.di-box {
  background: var(--card);
  color: var(--ink);
  border-radius: 16px;
  padding: 20px;
  max-width: 720px;
  width: 100%;
  margin: auto;
  box-shadow: 0 12px 40px rgba(0, 0, 0, 0.25);
}
.di-output {
  min-height: 320px;
  width: 100%;
}
.di-copy-error {
  color: var(--err);
  margin: 0 0 8px;
}
.di-confirm {
  max-width: 480px;
}
@media (max-width: 900px) {
  .di-main {
    grid-template-columns: 1fr;
    grid-template-areas:
      "canvas"
      "panel";
  }
  .di-header,
  .di-steps {
    padding-inline: 12px;
  }
  .di-next,
  .di-error {
    margin-inline: 12px;
  }
  .di-wrap {
    padding-inline: 12px;
  }
}
`;
