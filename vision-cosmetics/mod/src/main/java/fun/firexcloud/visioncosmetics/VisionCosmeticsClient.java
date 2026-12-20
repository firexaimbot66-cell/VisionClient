package fun.firexcloud.visioncosmetics;

import net.fabricmc.api.ClientModInitializer;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
import net.minecraft.client.MinecraftClient;
import net.minecraft.client.network.AbstractClientPlayerEntity;
import net.minecraft.particle.ParticleEffect;
import net.minecraft.particle.ParticleTypes;
import net.minecraft.util.math.Vec3d;

import java.util.Map;
import java.util.UUID;
import java.util.concurrent.ConcurrentHashMap;

/**
 * Vision Client cosmetics mod (client side).
 *
 * Renders OUR original free auras in-game from the particle recipes in
 * vision-cosmetics/catalog.json, and syncs every player's equipped outfit
 * from the Vision cosmetics backend so Vision Client users see each other.
 *
 * Status: starter source. It must be compiled against the exact Minecraft
 * version Vision Client ships (Fabric Loom, see build.gradle) and tested
 * in-game; cape/wings/hat model rendering hooks in via player render
 * feature renderers in the same package (next step).
 */
public class VisionCosmeticsClient implements ClientModInitializer {

    /** Backend base URL - point at FIRE's hosting when deployed. */
    public static final String BACKEND = "https://dash.firexcloud.fun/vision-cosmetics";

    /** uuid -> equipped slot -> item id, refreshed from the backend. */
    public static final Map<UUID, Map<String, String>> OUTFITS = new ConcurrentHashMap<>();

    private long tick = 0;

    @Override
    public void onInitializeClient() {
        OutfitSync.start(BACKEND, OUTFITS);
        ClientTickEvents.END_CLIENT_TICK.register(client -> {
            tick++;
            if (client.world == null) return;
            for (AbstractClientPlayerEntity player : client.world.getPlayers()) {
                // Performance: never render cosmetics for far-away players.
                if (client.player != null
                        && player.squaredDistanceTo(client.player) > 32 * 32) continue;
                Map<String, String> outfit = OUTFITS.get(player.getUuid());
                if (outfit == null) continue;
                String aura = outfit.get("aura");
                if (aura != null) AuraRenderer.render(client, player, aura, tick);
            }
        });
    }

    static ParticleEffect particleFor(String kind) {
        return switch (kind) {
            case "bubble" -> ParticleTypes.BUBBLE;
            case "cloud" -> ParticleTypes.CLOUD;
            case "snowflake" -> ParticleTypes.SNOWFLAKE;
            case "star" -> ParticleTypes.FIREWORK;
            case "paw", "heart" -> ParticleTypes.HEART;
            case "petal" -> ParticleTypes.CHERRY_LEAVES;
            case "note" -> ParticleTypes.NOTE;
            case "spark" -> ParticleTypes.ELECTRIC_SPARK;
            case "moon" -> ParticleTypes.GLOW;
            case "crystal" -> ParticleTypes.END_ROD;
            case "leaf" -> ParticleTypes.FALLING_LEAVES; // custom sprites: register own particle types
            case "fire" -> ParticleTypes.FLAME;
            case "soul" -> ParticleTypes.SOUL_FIRE_FLAME;
            case "ender" -> ParticleTypes.PORTAL;
            case "smoke" -> ParticleTypes.CAMPFIRE_COSY_SMOKE;
            case "rune" -> ParticleTypes.ENCHANT;
            case "rain" -> ParticleTypes.FALLING_WATER;
            case "dragon_breath" -> ParticleTypes.DRAGON_BREATH;
            default -> ParticleTypes.END_ROD;  // "glow"
        };
    }

    static Vec3d pos(AbstractClientPlayerEntity p) {
        return new Vec3d(p.getX(), p.getY(), p.getZ());
    }
}
