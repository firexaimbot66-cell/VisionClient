package fun.firexcloud.visioncosmetics;

import net.minecraft.client.MinecraftClient;
import net.minecraft.client.network.AbstractClientPlayerEntity;
import net.minecraft.particle.ParticleEffect;
import net.minecraft.util.math.Vec3d;

import java.util.Map;

/**
 * Renders Vision Client's original aura recipes (catalog.json "particles").
 * Shapes: orbit, helix, ring, dome_fall, trail, figure_eight.
 * Recipes are mirrored here so the mod works offline; keep in sync with
 * vision-cosmetics/catalog.json (backend /catalog is the source of truth).
 */
public final class AuraRenderer {

    private record Recipe(String shape, String particle, int count,
                          double radius, double speed, double rise) {}

    private static final Map<String, Recipe> RECIPES = Map.of(
        "aura-bubble-halo",    new Recipe("orbit",        "bubble",    14, 0.90, 0.60,  0.15),
        "aura-pawprint-trail", new Recipe("trail",        "paw",        2, 0.25, 0.20,  0.02),
        "aura-cloud-puffs",    new Recipe("ring",         "cloud",     10, 0.70, 0.35,  0.05),
        "aura-aurora-ribbons", new Recipe("helix",        "glow",      22, 0.65, 1.10,  0.35),
        "aura-snow-globe",     new Recipe("dome_fall",    "snowflake", 26, 1.10, 0.40, -0.25),
        "aura-firefly-orbit",  new Recipe("figure_eight", "glow",      12, 0.85, 0.80,  0.10),
        "aura-starfall",       new Recipe("dome_fall",    "star",      16, 0.80, 0.50, -0.40),
        "aura-petal-storm",    new Recipe("vortex",       "petal",     24, 0.90, 1.20,  0.20),
        "aura-comet-tail",     new Recipe("orbit",        "glow",      18, 1.10, 1.60,  0.05),
        "aura-rainbow-ring",   new Recipe("ring",         "glow",      24, 0.85, 1.00,  0.03),
        "aura-music-notes",    new Recipe("rise",         "note",      10, 0.60, 0.70,  0.45),
        "aura-lightning-sparks", new Recipe("burst",      "spark",     16, 0.70, 1.80,  0.10),
        "aura-heart-orbit",    new Recipe("orbit",        "heart",     10, 0.80, 0.90,  0.12),
        "aura-moon-phase",     new Recipe("orbit",        "moon",       8, 0.75, 0.50,  0.05),
        "aura-crystal-shards", new Recipe("orbit",        "crystal",    9, 0.95, 0.70,  0.08),
        "aura-bubble-rise",    new Recipe("rise",         "bubble",    20, 0.70, 0.80,  0.60),
        "aura-leaf-swirl",     new Recipe("helix",        "leaf",      18, 0.80, 1.00,  0.30),
        "aura-frost-breath",   new Recipe("ring",         "cloud",     14, 0.75, 0.45,  0.02),
        "aura-sunbeam",        new Recipe("dome_fall",    "glow",      18, 1.00, 0.60, -0.35)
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
