import java.util.List;
import java.util.Random;
import java.util.concurrent.ThreadLocalRandom;

public class RandomNumbers {

    private static final Random random = new Random();

    public static String randomItem(List<String> items) {
        if (items == null || items.isEmpty()) {
            throw new IllegalArgumentException("Lijst is leeg of null");
        }
        return items.get(random.nextInt(items.size()));
    }

    // 🔹 Random int (min inclusive, max exclusive)
    public static int randomInt(int min, int max) {
        return ThreadLocalRandom.current().nextInt(min, max);
    }

    // 🔹 Random double (min inclusive, max exclusive)
    public static double randomDouble(double min, double max) {
        return ThreadLocalRandom.current().nextDouble(min, max);
    }

    // 🔹 Random boolean
    public static boolean randomBoolean() {
        return random.nextBoolean();
    }

    // 🔹 Random element uit lijst
    public static <T> T randomElement(List<T> list) {
        if (list == null || list.isEmpty()) {
            throw new IllegalArgumentException("Lijst is leeg of null");
        }
        return list.get(random.nextInt(list.size()));
    }

    // 🔹 Random string (letters)
    public static String randomString(int length) {
        String letters = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
        StringBuilder sb = new StringBuilder();

        for (int i = 0; i < length; i++) {
            sb.append(letters.charAt(random.nextInt(letters.length())));
        }
        return sb.toString();
    }

    // 🔹 Random string (letters + cijfers)
    public static String randomAlphaNumeric(int length) {
        String chars = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
        StringBuilder sb = new StringBuilder();

        for (int i = 0; i < length; i++) {
            sb.append(chars.charAt(random.nextInt(chars.length())));
        }
        return sb.toString();
    }

    // 🔹 Kans-based true (bijv. 0.7 = 70% kans)
    public static boolean chance(double probability) {
        return random.nextDouble() < probability;
    }

    // 🔹 Random even getal
    public static int randomEven(int min, int max) {
        int num;
        do {
            num = randomInt(min, max);
        } while (num % 2 != 0);
        return num;
    }
}
