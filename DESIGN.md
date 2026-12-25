# Scorch — Design System (`DESIGN.md`)

## Visual Direction (Operate Mode)
**Graphite & Warm Ember** — flat dark surfaces paired with one warm ember accent (`#EE6352`) inspired by the crimson IGNIX F7 Extreme shell, optional Windows 11 Mica translucency, and strictly restrained status colors.

## Palette & Contrast Floor
All text tokens meet or exceed **WCAG AA ≥ 4.5:1** contrast on their host surface.

| Token | Hex | Role |
| --- | --- | --- |
| `BG` | `#111318` | Primary content ground |
| `SIDEBAR` | `#0E1014` | Left navigation rail (220 px, translucent when Mica active) |
| `CARD` | `#1A1D24` | Flat elevated section surfaces (10 px radius, 1 px `BORDER_SOFT`) |
| `FIELD` | `#14171D` | Input fields & unselected control tracks |
| `BORDER` / `BORDER_SOFT` | `#2E343F` / `#232831` | Control strokes and hairline dividers |
| `TEXT` / `MID` | `#E8EAED` / `#B4BAC4` | Primary headings, values, and secondary body copy |
| `MUTED` / `FAINT` | `#98A0AD` / `#88909E` | Section labels and metadata (≥ 5.1:1 on `CARD`) |
| `ACCENT` / `ACCENT_SOFT` | `#EE6352` / `#2B1A19` | Primary CTA, active nav tint, selected controls |
| `GREEN` / `AMBER` / `RED` | `#6CC67A` / `#E3B35C` / `#E86A62` | Connection, warning, and destructive/error states |

## Typography
- **UI**: Bundled `Inter` across a strict 6-step scale (`11`, `12`, `13.5`, `16`, `22`, `32` px) to keep the GPU glyph atlas compact.
- **Technical Figures**: System monospace (`Consolas` / `Cascadia Mono`) strictly for DPI, Hz, ms, voltage, percentages, and flash data.

## Signature Move
**Interactive Top-Down Hardware Diagrams & DPI Stage Bar Strip** — real F7 Extreme hardware photography, clickable DPI stage bars colored by hardware LED RGB, numbered 5-button mouse callouts, and a live ±30° rotated mouse outline preview.

## Craft Constraints
- Zero C dependencies, zero nested cards, zero one-sided stripe borders, single uniform stroke weight (1.4 px) across all custom vector icons.
- Every hardware write is diffed and read-back verified; failed writes preserve unsaved draft edits.
