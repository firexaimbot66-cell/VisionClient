package fun.firexcloud.visioncosmetics;

import java.net.URI;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.time.Duration;
import java.util.HashMap;
import java.util.Map;
import java.util.UUID;
import java.util.concurrent.Executors;
import java.util.concurrent.TimeUnit;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * Polls the Vision cosmetics backend for outfits of players in view.
 * Simple regex parsing keeps the mod dependency-free; swap for Gson
 * (bundled with Minecraft) when wiring the real player list.
 */
public final class OutfitSync {

    private static final Pattern SLOT =
        Pattern.compile("\"(cape|aura|wings|hat|emote|pet|shoulder|nameplate|backpack|boots|glove|glasses)\"\\s*:\\s*\"([^\"]+)\"");

    private OutfitSync() {}

    public static void start(String backend, Map<UUID, Map<String, String>> outfits) {
        HttpClient http = HttpClient.newBuilder()
            .connectTimeout(Duration.ofSeconds(5)).build();
        Executors.newSingleThreadScheduledExecutor(r -> {
            Thread t = new Thread(r, "vision-cosmetics-sync");
            t.setDaemon(true);
            return t;
        }).scheduleAtFixedRate(() -> {
            try {
                // TODO: build the uuid list from MinecraftClient world players.
                HttpRequest req = HttpRequest.newBuilder()
                    .uri(URI.create(backend + "/players?uuids="))
                    .timeout(Duration.ofSeconds(5)).GET().build();
                String body = http.send(req, HttpResponse.BodyHandlers.ofString()).body();
                // Response shape: {"players":[{"uuid":"...","equipped":{...}}]}
                for (String chunk : body.split("\\{\"uuid\":\"")) {
                    if (chunk.length() < 36) continue;
                    UUID uuid;
                    try { uuid = UUID.fromString(chunk.substring(0, 36)); }
                    catch (IllegalArgumentException e) { continue; }
                    Map<String, String> equipped = new HashMap<>();
                    Matcher m = SLOT.matcher(chunk);
                    while (m.find()) equipped.put(m.group(1), m.group(2));
                    outfits.put(uuid, equipped);
                }
            } catch (Exception ignored) {
                // Backend offline: cosmetics just don't show, game unaffected.
            }
        }, 5, 15, TimeUnit.SECONDS);
    }
}
