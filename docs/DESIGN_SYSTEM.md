# Zedko design system

This is the contract between `ui-kit`, `ui-shell` and the products. It exists so
that a new screen cannot quietly invent a different visual language. A rule here
is only a rule if something enforces it — each one names its guard.

The position: **chrome is neutral, brand is one accent, behaviour is invariant.**
Zedko POS is a till used standing up, at arm's length, by someone who may be
holding change and watching a customer. Consistency is not a style preference
here; it is how a cashier works without looking.

## 1. Tokens, never literals

Every colour, size, radius, spacing step and row height comes from `ui-kit`.
`Rgb`, `Palette`, `SPACING`, `RADII`, `TYPE`, `DENSITY` and the semantic families
(`medium`, `semibold`, `numeric`) are the complete vocabulary.

| Rule | Guard |
|---|---|
| No `Color32::from_rgb` in a product screen. Put the colour in the product's `theme.rs` and expose it as a named value. | `scripts/check-design-tokens.sh` in each product |
| No `FontId::proportional(17.0)` or `FontId::new(20.0, …)` in a product. Add a step to `TYPE` if a job is missing. | same script |
| No bare `egui::Modal::new` outside the product's shared dialog helper. | same script |

A colour that carries meaning belongs in `Palette`. A colour that carries *no*
meaning — a chart series that must not read as a state — belongs in the product's
theme module with a comment explaining why it is not the accent.

## 2. One primary action per view

`components::primary_button` is the only filled action in a view. Secondary
actions are neutral buttons or icon buttons; row-level actions live behind one
"More actions" menu. Destructive actions are never the primary, and irreversible
actions ask again with a **named** confirmation ("Confirm received"), never a
generic "Are you sure?".

Modal depth is one. A dialog may open nothing on top of it. `Enter` commits,
`Escape` closes, and both do the same thing on every screen.

## 3. Behaviour is invariant

The navigation contract — F1–F4, `Ctrl+B`, `Ctrl+P`, `Ctrl+T`, `Ctrl+L`,
`Ctrl+Enter`/`F12` — is frozen. New features go into an existing panel, the
command palette, or a row menu. No new global key without a registry entry in
the product's `commands.rs` and a matching snapshot assertion.

This is deliberate. Major POS platforms lose cashier conditioning when a forced
update moves a control; the least expensive update is the one that changes no
motor sequence at all.

## 4. Status is never colour alone

`components::badge` is the one pill. State is carried by its **word** first; the
colour reinforces it. Any new status needs both a label and a palette role. A
toast may confirm a reversible action; a blocking condition gets an inline
reason and a named next step that does not disappear.

## 5. Density and touch are different problems

`DENSITY.compact` (32) and `DENSITY.comfortable` (40) are the row heights for
ledgers, catalogues and tables. `DENSITY.touch_min` (44) is the floor for controls
on the counter. The counter keeps its floor in every density setting; a manager
asking for more rows must not shrink the Pay button.

## 6. Appearance

Light is the default: a till sits under shop lighting, and a dark screen reads
as a dead terminal to a customer. Dark and Contrast are destinations, not
variations of one flag. `Theme::parse` must accept every stored spelling and
fall back to Light for an unknown value, so a hand-edited settings file never
stops the till opening.

Surfaces are tonal (`bg`, `surface`, `surface_alt`) separated by hairlines. No
drop shadows. Focus is one 2px accent ring on every focusable control.

## 7. Governance, not a component dump

Adding a component is a decision, not a reflex. Before adding one:

1. Show the problem in two product screens, not one.
2. Check `ui-kit::components` for something already doing the job.
3. Add it to `ui-kit` with a doc comment naming the job and the rule it enforces.
4. Add the guard that stops a product from reimplementing it.

A design system that only achieves consistency after every screen is manually
audited is not a design system. The checks above are part of CI, not a checklist
for a human to forget.
