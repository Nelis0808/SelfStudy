public class String_Ops {
    private String hello = "Hello";
    private String world = "World!";

    public String_Ops () {
        String combined = hello + " " + world;
        System.out.println(combined);

        String combined2 = String.format("%s %s", hello, world);
        char firstChar = hello.charAt(0);

        int parsed = Integer.parseInt("123");

        String substring = hello.substring(1, 4); // "ell"
        String replaced = hello.replace("l", "x"); // "Hexxo"
        String[] split = hello.split("l"); // ["He", "", "o"]
        String lower = hello.toLowerCase(); // "hello"
        String upper = hello.toUpperCase(); // "HELLO"
        boolean startsWithH = hello.startsWith("H"); // true
        boolean endsWithO = hello.endsWith("o"); // true
        boolean containsL = hello.contains("l"); // true
        int length = hello.length(); // 5
        int indexOfL = hello.indexOf("l"); // 2
        int lastIndexOfL = hello.lastIndexOf("l"); // 3
        boolean equalsWorld = hello.equals(world); // false

        // Vergelijking zonder hoofdlettergevoeligheid
        boolean equalsIgnoreCase = hello.equalsIgnoreCase("hello"); // true
    
        // Prints "Hello World!"
        StringBuilder sb = new StringBuilder();
        sb.append("Hello");
        sb.append(" World!");
    }
}
