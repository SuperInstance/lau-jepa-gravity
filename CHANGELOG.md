# Changelog

## 0.2.0

- `should_escalate` and `should_call` could never be true by default. They now look at recent response success.
- NaN and out-of-range input is rejected; `update`, `record_interaction` and `record` return whether it was used.
- Style keywords are matched as whole words. Empty text is `Mixed`.
- `decay` now updates the room's parameters.
- A room is listed in one cluster; ties are broken by name; a NaN target has no closest room.
- History, placeholder responses and zoom depth are bounded.
- README and description no longer suggest there is a JEPA model.
