/**
 * Page-local styles for the section page. The mockup is the source of truth
 * for colours and layout; everything is scoped under `.section-page` so the
 * rest of the app shell is untouched. No external font or network asset.
 */
export const SECTION_PAGE_CSS = `
.section-page {
  --sp-g: #2f5d3a;
  --sp-l: #a9cc58;
  --sp-bg: #f2f5ee;
  --sp-ink: #1f2a24;
  --sp-mut: #4d5c52;
  --sp-line: #d5ddd0;
  --sp-br: #9a4d06;
  --sp-brbg: #fff1e0;
  min-height: 100vh;
  background: var(--sp-bg);
  color: var(--sp-ink);
  font-family: Vazirmatn, Tahoma, sans-serif;
  font-size: 14px;
  line-height: 1.8;
  padding-top: env(safe-area-inset-top, 0px);
  padding-bottom: env(safe-area-inset-bottom, 0px);
}
.section-page *,
.section-page *::before,
.section-page *::after {
  box-sizing: border-box;
}
.section-page button,
.section-page input,
.section-page select {
  font-family: inherit;
  font-size: 14px;
  color: var(--sp-ink);
}
.section-page button:focus-visible,
.section-page input:focus-visible,
.section-page select:focus-visible,
.section-page summary:focus-visible,
.section-page a:focus-visible {
  outline: 3px solid var(--sp-g);
  outline-offset: 2px;
}
.sp-app {
  max-width: 900px;
  margin: 0 auto;
  padding: 20px 24px 48px;
  display: flex;
  flex-direction: column;
  gap: 18px;
}
.sp-row {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
  align-items: center;
}
.sp-btn {
  height: 44px;
  padding: 0 20px;
  border-radius: 22px;
  border: 1px solid var(--sp-g);
  background: #fff;
  color: var(--sp-g);
  cursor: pointer;
}
.sp-btn.sp-sm {
  height: 40px;
  padding: 0 14px;
}
.sp-btn:disabled {
  opacity: 0.5;
  cursor: default;
}
.sp-proj {
  align-self: center;
  min-height: 44px;
  padding: 0 14px;
  border: 0;
  background: transparent;
  color: var(--sp-g);
  font-size: 14px;
  cursor: pointer;
}
.sp-top {
  position: relative;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 44px;
}
.sp-vines {
  position: absolute;
  inset-inline-start: 0;
  top: 0;
  pointer-events: none;
  z-index: 0;
}
.sp-core {
  position: relative;
  z-index: 1;
  width: 260px;
  max-width: 80%;
  height: 130px;
  border: 0;
  border-radius: 0 0 130px 130px;
  background: var(--sp-g);
  color: #fff;
  display: flex;
  align-items: flex-end;
  justify-content: center;
  text-align: center;
  padding: 0 40px 26px;
  font-size: 20px;
  font-weight: 700;
  cursor: pointer;
}
.sp-vine {
  position: relative;
  z-index: 1;
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 12px;
}
.sp-vine.sp-vine-list {
  flex-direction: column;
  align-items: stretch;
  flex-wrap: nowrap;
  width: min(420px, 100%);
}
.sp-leafbtn {
  min-height: 56px;
  padding: 4px 12px;
  border: 1px solid var(--sp-line);
  border-radius: 28px;
  background: #fff;
  display: flex;
  align-items: center;
  gap: 8px;
  cursor: pointer;
  text-align: start;
}
.sp-leafbtn[aria-current="true"] {
  background: #e8f1cf;
  border-color: var(--sp-l);
  font-weight: 700;
}
.sp-leafbtn small {
  font-size: 11px;
  font-weight: 400;
  color: var(--sp-mut);
  margin-inline-start: auto;
}
.sp-ptitle h1 {
  margin: 0;
  font-size: 28px;
}
.sp-badge {
  display: inline-flex;
  align-items: center;
  height: 28px;
  padding: 0 12px;
  border-radius: 14px;
  border: 1px solid var(--sp-line);
  font-size: 13px;
  background: #fff;
}
.sp-badge.sp-shared {
  border-color: var(--sp-br);
  background: var(--sp-brbg);
  color: var(--sp-br);
  font-weight: 700;
}
.sp-panel {
  background: #fff;
  border: 2px solid var(--sp-l);
  border-radius: 24px;
  padding: 28px;
  display: flex;
  flex-direction: column;
  gap: 20px;
  min-width: 0;
}
.sp-panel h2 {
  margin: 0;
  font-size: 18px;
  color: var(--sp-g);
}
.sp-panel p {
  margin: 0;
  line-height: 1.9;
  color: var(--sp-mut);
}
.sp-panel a {
  color: var(--sp-g);
}
.sp-src {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 14px 16px;
  border-radius: 16px;
  background: var(--sp-bg);
}
.sp-warn {
  padding: 10px 14px;
  border-radius: 12px;
  background: var(--sp-brbg);
  color: var(--sp-br);
  line-height: 1.8;
}
.sp-item {
  display: flex;
  gap: 6px;
  flex-wrap: wrap;
  align-items: center;
}
.section-page input:not([type="checkbox"]),
.section-page select {
  height: 40px;
  border: 1px solid var(--sp-line);
  border-radius: 12px;
  padding: 0 10px;
  background: #fff;
  min-width: 0;
  flex: 1 1 150px;
}
.sp-item input:first-child {
  font-weight: 700;
}
.sp-x {
  width: auto;
  min-width: 40px;
  height: 40px;
  padding: 0 8px;
  border-radius: 20px;
  border: 1px solid var(--sp-line);
  background: #fff;
  color: var(--sp-mut);
  cursor: pointer;
}
.sp-empty {
  border: 2px dashed var(--sp-l);
  border-radius: 16px;
  padding: 16px;
  color: var(--sp-mut);
  line-height: 1.9;
}
.sp-seg {
  display: flex;
  gap: 0;
  flex-wrap: wrap;
}
.sp-seg button {
  height: 44px;
  padding: 0 18px;
  border: 1px solid var(--sp-g);
  background: #fff;
  color: var(--sp-g);
  cursor: pointer;
}
.sp-seg button:first-child {
  border-radius: 0 22px 22px 0;
}
.sp-seg button:last-child {
  border-radius: 22px 0 0 22px;
}
.sp-seg button[aria-pressed="true"] {
  background: var(--sp-g);
  color: #fff;
}
.sp-tcard {
  border: 1px solid #cdd8c6;
  border-radius: 12px;
  padding: 10px;
  margin: 8px 0;
  display: flex;
  flex-direction: column;
  gap: 6px;
  min-width: 0;
}
.sp-tcard.sp-now {
  border: 2px solid var(--sp-br);
}
.sp-tcard input,
.sp-tcard select {
  width: 100%;
  box-sizing: border-box;
  flex: 1 1 auto;
}
.sp-fold {
  border-top: 1px solid #cdd8c6;
}
.sp-fold > summary {
  cursor: pointer;
  font-weight: 700;
  padding: 12px 0;
  min-height: 44px;
  color: var(--sp-g);
}
.sp-close-form {
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.sp-error {
  padding: 10px 14px;
  border-radius: 12px;
  background: var(--sp-brbg);
  color: var(--sp-br);
  display: flex;
  gap: 8px;
  align-items: center;
  flex-wrap: wrap;
}
.sp-loading {
  padding: 24px;
  color: var(--sp-mut);
}
.sp-subpart-badge {
  margin-inline-start: 8px;
}
@media (prefers-reduced-motion: reduce) {
  .section-page * {
    animation: none !important;
    transition: none !important;
  }
}
@media (max-width: 760px) {
  .sp-app {
    padding: 16px;
  }
  .sp-panel {
    padding: 20px;
  }
  .sp-ptitle h1 {
    font-size: 24px;
  }
  .sp-vine {
    flex-direction: column;
    align-items: stretch;
    flex-wrap: nowrap;
    margin-inline-start: 28px;
  }
  .sp-vine.sp-vine-list {
    width: auto;
  }
  .sp-leafbtn {
    width: 100%;
    justify-content: flex-start;
  }
}
`;
