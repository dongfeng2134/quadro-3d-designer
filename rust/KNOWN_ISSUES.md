# Unresolved / TODO

## 45° corner "Flip Direction" remains specification-deferred (2026-06-14)

The `FLIP_CORNER` action in `rust/quadro-domain/src/port.rs` preserves the
captured baseline behavior, which does not yet match the user's intended
result.

**User intent (their words):** flipping should flip *the 45° joint*, NOT the
diagonal tube. "你相当于翻转了斜边管子的两端了" — the current behavior is
perceived as swapping/flipping the diagonal tube's two ends, which is wrong.

**Confirmed-ish goal:** P (endpoint) and F (far end) stay fixed; the diagonal
tube keeps the same length/direction; the 8.28cm stub (corner piece) moves from
the P-end to the F-end; intermediate point S moves. BUT the current
implementation (which translates the tube toward P by the stub length and moves
the stub to the far end) still reads as "flipping the tube" to the user.

**Current model:** `Corner { joint_pos, socket_pos, dir, flip }`. A corner is the
8.28cm = (√2−1)/2·span stub from joint→socket; the diagonal tube attaches at the
socket. `FLIP_CORNER` currently relocates the attached tube + stub (see the
near↔far branch). The user says this is not it.

**Open question:** exactly which of P / S / F move on flip, and does the tube
stay completely in place (only the small elbow piece mirrors)? Needs a concrete
before/after diagram from the user. Do NOT keep guessing — get the spec first.

Status: deferred by user ("我们完了再改吧").
