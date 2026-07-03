import java.util.*;

public class Array_Ops {

    private List<String> nameList;

    // List.of() is immutable: constantes
    // Arrays.asList() mutable: set, remove, etc.

    public Array_Ops() {

        // 🔹 Start array
        String[] names = {"Jan", "Piet", "Klaas"};

        // 🔹 Fill array
        Arrays.fill(names, "onbekend");

        // 🔹 Maak MUTABLE lijst (belangrijk!)
        nameList = new ArrayList<>(Arrays.asList(names));

        // 🔹 Print
        printAll();

        // 🔹 Basic info
        System.out.println("Is empty: " + nameList.isEmpty());
        System.out.println("Size: " + nameList.size());

        // 🔹 Add
        nameList.add("Klaas");
        nameList.addAll(Arrays.asList("Jan", "Piet", "Klaas"));
        nameList.add(0, "Eerste"); // addFirst alternatief

        // 🔹 Sublist
        List<String> sub = nameList.subList(0, Math.min(2, nameList.size()));

        // 🔹 Get
        if (!nameList.isEmpty()) {
            System.out.println("First: " + nameList.get(0));
        }

        // 🔹 Set
        if (!nameList.isEmpty()) {
            nameList.set(0, "Jan");
        }

        // 🔹 Contains
        nameList.contains("Klaas");
        nameList.containsAll(List.of("Jan", "Piet", "Klaas"));

        // 🔹 Index
        nameList.indexOf("Klaas");

        // 🔹 Remove veilig
        nameList.removeIf(n -> n.startsWith("J"));

        // 🔹 Sort
        nameList.sort(String::compareTo);

        // 🔹 Streams
        nameList.stream()
                .filter(n -> n.startsWith("K"))
                .forEach(System.out::println);

        nameList.stream()
                .map(String::toUpperCase)
                .forEach(System.out::println);

        // 🔹 Iterator (veilig verwijderen)
        nameList.iterator().forEachRemaining(n -> {
            if (n.equals("Piet")) {
                nameList.remove(n);
            }
        });

        // 🔹 Replace
        nameList.replaceAll(String::toUpperCase);
        List<String> copy = nameList;
        nameList.replaceAll(_ -> "Hallo");
        nameList = copy;

        // 🔹 Retain
        nameList.retainAll(List.of("JAN", "PIET", "KLAAS"));

        // 🔹 Integer lijst
        List<Integer> intList = new ArrayList<>(Arrays.asList(1, 2, 3, 4, 5));
        intList.stream()
                .filter(n -> n % 2 == 0)
                .forEach(System.out::println);

        intList.sort(Integer::compareTo);

        // 🔹 Array conversie
        String[] arr = nameList.toArray(String[]::new);

        // 🔹 Immutable list (let op!)
        List<String> list = List.of("Klaas", "Jan");
        list.add("Piet"); // UnsupportedOperationException

        // Nieuwe list maken van array
        list = new ArrayList<>(Arrays.asList(arr));
        list.add("Piet"); // Nu kan het wel
    }

    // 🔹 Helper method
    private void printAll() {
        for (String name : nameList) {
            System.out.println(name);
        }
    }
}