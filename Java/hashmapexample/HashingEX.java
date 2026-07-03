package hashmapexample;
import java.util.HashMap;
import java.util.Set;

public class HashingEX {
    public HashingEX() {
        HashMap<String, Double> map = new HashMap();

        map.put("apple", 0.50);
        map.put("orange", 1.50);
        map.put("banana", 1.50);
        map.put("coconut", 3.50);

        map.remove("orange");

        Double price = map.get("apple");

        boolean containsBanana = map.containsKey("banana");
        if (containsBanana);
            price = map.get("banana");

        boolean doesContain = map.containsValue(1.50);

        int size = map.size();

        Set<String> allKeys = map.keySet();
        for (String key : allKeys) {
            System.out.println(key + " $" + map.get(key));
        }
    }
}
