# Vision Client performance

Goal: maximum FPS and smooth frame times, especially on low-end PCs.
Honest note: no launcher can guarantee "double FPS" on every PC - the gains
depend on the hardware and world. What we do is remove every bottleneck we
control: JVM tuning, heap sizing, launcher overhead, in-game settings, and
the performance mod stack. On a weak PC that is typically the difference
between unplayable and smooth, and often close to double vs vanilla defaults.

## Already in the code

- **JVM/GC tuning** (`packages/oneclient_mc/src/arguments.rs`): G1GC tuned
  for short pauses (40ms target, region sizing by heap, reserve percent,
  early mixed GC, string deduplication), ZGC on big machines, heap
  pre-touch, explicit-GC ignored, 1GB initial heap to avoid resize stutter.
  User launch args always win over these defaults.
- **Heap auto-sizing** by total RAM (1.5GB on 4GB PCs up to 4GB), so the
  game never starves Windows or swaps on low-end machines.
- **Launcher overhead cut**: dynamic background off, fewer parallel
  downloads competing with the game, crash reporting off, self-update off.
  Release build is already fat-LTO + opt-level 3.
- **Cosmetics mod**: auras only render within 32 blocks, particle counts
  are capped and spread across ticks.

## In-game settings preset

Applied automatically once per game directory on launch (marker file `.vision-performance-applied`); change anything afterwards and it stays changed.

`options-lowend.txt` in this folder: render distance 6, fast graphics,
minimal particles, clouds/entity shadows/smooth lighting off, VSync off,
unlimited FPS cap. Balanced preset: render distance 8-10, particles
"decreased", everything else the same.

## Performance mods to bundle (Modrinth slugs)

Sodium (already bundled) is the big one. Add these to the bundle for the
rest of the stack - all client-side, all free/open-source:

| Mod | Slug | What it does |
|---|---|---|
| Sodium | sodium | Rendering engine rewrite (bundled) |
| Lithium | lithium | Game logic/physics optimization |
| FerriteCore | ferritecore | Much lower RAM use |
| Entity Culling | entityculling | Skips rendering hidden entities |
| ImmediatelyFast | immediatelyfast | Faster text/HUD rendering |
| ModernFix | modernfix | Startup + memory fixes |
| Krypton | krypton | Network stack optimization |
| Dynamic FPS | dynamic-fps | Drops FPS when tabbed out (saves CPU/battery) |
| Exordium | exordium | Renders HUD/menus at lower rate |
| More Culling | moreculling | Extra block/entity culling |
| Particle Core | particle-core | Particle culling/caps |
| Memory Leak Fix | memoryleakfix | Fixes vanilla memory leaks |
| LazyDFU | lazydfu | Faster game startup |
| ThreadTweak | threadtweak | Thread priority tuning |

Check each mod supports the shipped Minecraft version before bundling;
never bundle two mods that do the same job (e.g. Sodium + OptiFine).
