---
"eigenstyle": minor
"eigenstyle-core": minor
---

Fingerprint annotations: the fingerprint document gains optional `channel_notes` (per-channel voice notes) and `cta_rules` (rules for closing with asks), folded from the brand-voice profile schema. Additive and optional — pre-fold fingerprint files load unchanged and un-annotated documents serialize byte-identically; the fields surface on `get_profile` when present and survive recompute. eigenstyle-gui and eigenstyle-tui inherit the workspace bump to 1.1.0.
