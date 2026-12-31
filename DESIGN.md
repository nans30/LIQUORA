# DESIGN.md — LIQUORA Visual System

## Brand Soul

- **Product:** LIQUORA
- **Mascot:** INKO (embodied in the ink-eye play mark inside the wordmark)
- **Tagline:** All Your Games. One Flow.
- **Mood:** Dark, Liquid Glass (restrained accent), Grunge, Underground, Minimalist
- **Design Read:** Desktop game launcher and achievement hub for PC gamers, built in an underground editorial dark aesthetic with crisp matte surfaces, portrait box-art framing, and calibrated liquid-glass overlays.
- **Dials:** `ENERGY 2 / RHYTHM 2 / MOTION 2`

## Color Palette (Locked)

| Token | Hex | Role & Written Purpose |
| --- | --- | --- |
| `--bg-main` | `#0A0A0C` | Primary obsidian canvas; dark base maximizes contrast for colorful game box art and lowers eye strain in dim gaming rooms (R-21). |
| `--bg-secondary` | `#121216` | Structural chrome (sidebar, recessed panels, inset trays) separating navigation from primary stage. |
| `--bg-card` | `#1A1A20` | Elevated content surfaces (cards, dialogs, interactive list rows) with subtle hairline borders (`rgba(245, 245, 245, 0.08)`). |
| `--text-primary` | `#F5F5F5` | High-contrast primary copy (>16:1 on `#0A0A0C`, >13:1 on `#1A1A20`). |
| `--text-secondary` | `#92929D` | Secondary labels, metadata, timestamps (5.9:1 on `#0A0A0C`, 5.0:1 on `#1A1A20` — passes WCAG AA 4.5:1). |
| `--accent-cyan` | `#00E5FF` | Primary interactive accent: Play actions, active navigation marker, focus ring, live process indicator. Used sparingly at focal moments. |
| `--accent-purple` | `#8B5CF6` | Secondary identity accent: INK Trophy rarity highlights, INKO mastery badges, secondary progression states. Never combined into generic cyan-to-purple page gradients (R-01). |

### INK Trophy Rarity Tokens

| Tier | Global Unlock Rate | XP | Color |
| --- | --- | --- | --- |
| Bronze | >= 50% | 10 | `#CD7F32` |
| Silver | 25% to < 50% | 25 | `#C0C5CE` |
| Gold | 10% to < 25% | 50 | `#F5C451` |
| Diamond | 1% to < 10% | 100 | `#38BDF8` |
| Legendary | < 1% | 200 | `#F97316` |
| INKO | 100% completion | 500 | `#8B5CF6` + `#00E5FF` edge |
| Unknown | Unavailable | 0 | `#6E6E7A` |

## Typography (Offline Bundled)

| Role | Font Family | Written Purpose |
| --- | --- | --- |
| Display & Titles | `Barlow Condensed` (600, 700, 800) | Condensed poster proportions echo underground gig flyers and vertical portrait game covers without falling into generic sans defaults (R-06). |
| Body & UI | `Plus Jakarta Sans` (400, 500, 600, 700) | Sharp geometric legibility at 13px–15px for game descriptions, settings, and metadata tables. |
| Telemetry & Code | `IBM Plex Mono` (400, 500, 600) | Tabular numerals (`font-variant-numeric: tabular-nums`) for playtime counters, startup timings, AppIDs, versions, and rarity percentages. |

## Surface, Glass, Radius & Motion Discipline

- **Glassmorphism Cap (R-10):** `backdrop-filter: blur(14px)` is strictly reserved for floating overlays only (custom frameless title bar when scrolled, context menus, modals, and achievement toasts). Regular cards, sidebars, and forms stay crisp opaque matte (`#121216` / `#1A1A20`) so hierarchy stays sharp.
- **Glow Cap (R-13):** Subtle cyan glow is allowed only on the primary Play/active focus element and INKO trophy toast edge. Never apply ambient glow to every card or badge.
- **Grunge Texture (R-07):** A subtle 2.5% SVG fractal grain overlay sits on the obsidian base canvas to give tactile underground ink character without hurting text legibility.
- **Radius Scale (R-11):** Structural containers use `8px` (`--radius-md`), compact controls/badges use `4px` (`--radius-sm`), portrait covers use `6px` (`--radius-cover`), and floating dialogs use `10px` (`--radius-lg`). Avoid uniform pill shapes everywhere.
- **Portrait Covers:** Standard `2:3` aspect ratio (`aspect-[2/3]`) with reserved dimensions (`R-40`), crisp hover elevation (`translateY(-3px)`), and clean title fallback when artwork is absent.
- **Icons (R-04):** Custom 1.75px angular geometric SVG icon set (`LiquoraIcons.tsx`) tailored to LIQUORA's sharp underground ink silhouette. Zero emojis as interface icons.
- **Motion (R-19):** Fast, physical transitions (`140ms` to `240ms`, ease-out cubic) for view transitions, sidebar collapse width, and achievement toast entrance. Fully respects `prefers-reduced-motion` and the in-app Reduced Motion setting.

## Accessibility & States

- Every interactive control uses native `<button>` or `<a href>`, `cursor: pointer`, clear `:focus-visible` cyan outline (`2px solid #00E5FF`, `offset 2px`), and keyboard operation (Tab, Enter, Space, Escape).
- Data-driven views always provide Empty, Loading (Skeleton), and Error states with clear cause and recovery action.
