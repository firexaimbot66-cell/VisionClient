package fun.firexcloud.visioncosmetics;

import net.minecraft.client.MinecraftClient;
import net.minecraft.client.network.AbstractClientPlayerEntity;
import net.minecraft.particle.ParticleEffect;
import net.minecraft.util.math.Vec3d;

import java.util.Map;

/**
 * Renders Vision Client's original aura recipes (catalog.json "particles").
 * Patterns: ring, orbit, rise (catalog.json v4).
 * Recipes are mirrored here so the mod works offline; keep in sync with
 * vision-cosmetics/catalog.json (backend /catalog is the source of truth).
 */
public final class AuraRenderer {

    private record Recipe(String shape, String particle, int count,
                          double radius, double speed, double rise) {}

    // Mirrors catalog.json v4 aura definitions (Minecraft particle type
    // names + spawn pattern only; no textures). Keep in sync with catalog.
    private static final Map<String, Recipe> RECIPES = Map.ofEntries(
        Map.entry("aura-fire", new Recipe("ring", "minecraft:flame", 26, 0.85, 1.40, 0.35)),
        Map.entry("aura-soul-fire", new Recipe("ring", "minecraft:soul_fire_flame", 24, 0.80, 1.10, 0.40)),
        Map.entry("aura-ender-portal", new Recipe("orbit", "minecraft:portal", 30, 0.95, 0.90, 0.15)),
        Map.entry("aura-dragon-breath", new Recipe("ring", "minecraft:dragon_breath", 26, 0.90, 1.20, 0.20)),
        Map.entry("aura-smoke", new Recipe("rise", "minecraft:smoke", 18, 0.65, 0.50, 0.35)),
        Map.entry("aura-enchant-runes", new Recipe("orbit", "minecraft:enchant", 26, 0.75, 1.00, 0.30)),
        Map.entry("aura-rain", new Recipe("orbit", "minecraft:rain", 34, 0.95, 0.60, -0.60)),
        Map.entry("aura-snow", new Recipe("orbit", "minecraft:snowflake", 30, 1.10, 0.40, -0.25)),
        Map.entry("aura-hearts", new Recipe("orbit", "minecraft:heart", 12, 0.80, 0.80, 0.10)),
        Map.entry("aura-notes", new Recipe("rise", "minecraft:note", 14, 0.60, 0.70, 0.45)),
        Map.entry("aura-leaves", new Recipe("orbit", "minecraft:cherry_leaves", 22, 0.90, 1.00, 0.10)),
        Map.entry("aura-bubbles", new Recipe("rise", "minecraft:bubble", 16, 0.90, 0.60, 0.18)),
        Map.entry("aura-glow-dust", new Recipe("orbit", "minecraft:glow", 20, 0.80, 0.70, 0.12)),
        Map.entry("aura-lightning", new Recipe("ring", "minecraft:electric_spark", 22, 0.90, 1.80, 0.05))
    );

    private AuraRenderer() {}

    public static void render(MinecraftClient client, AbstractClientPlayerEntity player,
                              String auraId, long tick) {
        Recipe r = RECIPES.get(auraId);
        if (r == null || client.world == null) return;
        // Spread spawns over ticks instead of bursting every tick.
        if (tick % 2 != 0) return;

        Vec3d base = VisionCosmeticsClient.pos(player);
        ParticleEffect particle = VisionCosmeticsClient.particleFor(r.particle());
        double t = tick * 0.05 * r.speed();

        for (int i = 0; i < Math.max(1, r.count() / 4); i++) {
            double phase = (double) i / Math.max(1, r.count() / 4) * Math.PI * 2;
            double x, y, z;
            switch (r.shape()) {
                case "helix" -> {
                    double a = t * 3 + phase;
                    x = base.x + Math.cos(a) * r.radius();
                    z = base.z + Math.sin(a) * r.radius();
                    y = base.y + ((t * 0.5 + phase / (Math.PI * 2)) % 1.8);
                }
                case "ring" -> {
                    double a = t + phase;
                    x = base.x + Math.cos(a) * r.radius();
                    z = base.z + Math.sin(a) * r.radius();
                    y = base.y + 0.15;
                }
                case "dome_fall" -> {
                    double a = phase + t * 0.3;
                    double rr = r.radius() * (0.4 + 0.6 * ((i * 37 % 10) / 10.0));
                    x = base.x + Math.cos(a) * rr;
                    z = base.z + Math.sin(a) * rr;
                    y = base.y + 2.2;
                }
                case "figure_eight" -> {
                    double a = t * 2 + phase;
                    x = base.x + Math.sin(a) * r.radius();
                    z = base.z + Math.sin(a) * Math.cos(a) * r.radius();
                    y = base.y + 1.0 + Math.sin(a * 2) * 0.3;
                }
                case "vortex" -> {
                    double a = t * 4 + phase;
                    double rr = r.radius() * (0.5 + 0.5 * Math.sin(t + phase));
                    x = base.x + Math.cos(a) * rr;
                    z = base.z + Math.sin(a) * rr;
                    y = base.y + ((t * 0.7 + phase / (Math.PI * 2)) % 2.0);
                }
                case "rise" -> {
                    double a = phase + t * 0.5;
                    x = base.x + Math.cos(a) * r.radius() * 0.7;
                    z = base.z + Math.sin(a) * r.radius() * 0.7;
                    y = base.y + 0.2;
                }
                case "burst" -> {
                    double a = phase + t * 6;
                    x = base.x + Math.cos(a) * r.radius() * 0.5;
                    z = base.z + Math.sin(a) * r.radius() * 0.5;
                    y = base.y + 1.0 + Math.sin(a * 3) * 0.6;
                }
                case "trail" -> {
                    x = base.x + (i % 2 == 0 ? 0.18 : -0.18);
                    z = base.z;
                    y = base.y + 0.05;
                }
                default -> { // orbit
                    double a = t * 2 + phase;
                    x = base.x + Math.cos(a) * r.radius();
                    z = base.z + Math.sin(a) * r.radius();
                    y = base.y + 1.1 + Math.sin(t * 3 + phase) * 0.25;
                }
            }
            client.world.addParticle(particle, x, y, z, 0, r.rise() * 0.1, 0);
        }
    }
}
