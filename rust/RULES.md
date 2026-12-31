# Port Rules

- Browser UI regressions must click or drag the visible canvas at the on-screen coordinates and compare the resulting behavior; hidden accessibility controls and injected actions may test accessibility or reducers but never prove that visible controls work.
- Hovering a connector must match the reference highlight, and clicking it must show the original Three.js 3D cylinder-and-cone direction arrows with matching colors, scale, and hit targets rather than 2D screen dots.
- Hovering a direction arrow must scale it 1.4x with emissive highlighting, and changing the selected connector must redraw the arrows at that newly selected connector before presenting the frame.
- A short pointer jitter that starts on a selectable 3D object must still count as a click on that object, so a selection change is never lost merely because egui classified the pointer release as a drag.
- Object ID seeds must advance from the current time instead of restarting at a fixed constant across reloads, and loaded or imported designs with duplicate IDs must be repaired so selection and connector-anchored controls remain unambiguous.
