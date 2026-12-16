# Grayman theme

## Design intent

A quiet, neutral desktop that avoids visual noise: graphite surfaces, soft grey
text, desaturated steel accents, thin borders, and restrained state colors.
This is an aesthetic and usability profile, not a concealment or anonymity
feature.

## Palette

| Token | Hex | Use |
|---|---:|---|
| Background | `#17191C` | Desktop and empty workspace |
| Surface | `#202328` | Panels and bars |
| Raised surface | `#292D33` | Menus and focused containers |
| Border | `#3B4149` | Dividers and outlines |
| Text | `#D0D3D7` | Primary labels |
| Muted text | `#9299A2` | Secondary labels |
| Accent | `#8796A5` | Selected controls and links |
| Focus | `#B0BAC4` | Keyboard focus |
| Warning | `#B59B70` | Warnings |
| Error | `#B77D7D` | Errors only |
| Success | `#8FA995` | Success state |

## Interaction rules

- Prefer stable, subtle focus outlines over flashing or glitch animations.
- Keep motion short and optional; respect reduced-motion preferences.
- Avoid animated scanlines, noisy backgrounds, and attention-grabbing status
  effects by default.
- Use text labels and accessible contrast; color must not be the only status
  indicator.
- Keep the panel compact and configurable. Default status should show only
  workspace, layout, and essential system state.
- Never display sensitive window titles, paths, network identifiers, or
  clipboard contents in the panel by default.
- Provide a quiet mode that hides optional panel text and notifications.

## Implementation status

The Rust library exports semantic Grayman color tokens in `theme::grayman`.
The actual Smithay renderer, panel, notification UI, and settings interface are
not complete yet; these tokens are ready for those components to consume.
