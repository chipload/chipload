# Spec: turning snapping off without Alt

Status: **approved** (2026-12-16, the user: "go ahead as recommended"), built.
Issue #27 (Tom, Linux Mint).

## 1. Why

While drawing, dragging or measuring, a point snaps to the drawing and else to the grid;
holding Alt places it exactly where the pointer is. On Linux Mint (Cinnamon), and on many
other Linux desktops, the window manager takes Alt+click and Alt+drag to move windows: the
click never reaches Chipload, so a point can't be placed off the grid at all. Tracing a
picture needs exactly that.

## 2. What changes

- **A Snap setting**, on by default and remembered in the app settings (`snap`, optional,
  missing: on; no format bump). Off, every canvas point goes where the pointer is, exactly
  as with Alt held: the canvas treats "snap off" as Alt held (`Keys.alt`), so every tool
  that honours Alt (drawing, handles, the Compass, measuring, offset, moving instances and
  the work zero) honours the setting.
- **Where:** F9 (View group of the shortcuts), a **Snap** button with a magnet next to
  *Grid* at the canvas's edge, and *View > Snap to grid and shapes*. Alt keeps working.
- Shift's 15° steps are not snapping and stay.

## 3. Tests

- In the window: a polyline's first click lands on the grid; after F9 it lands where the
  pointer is, without Alt; F9 again turns snapping back on.
