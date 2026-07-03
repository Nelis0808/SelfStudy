public class Optional_EX_Car {

    private String kenteken;
    private String kleur;

    private Optional_EX_Car(Builder builder) {
        this.kenteken = builder.kenteken;
        this.kleur = builder.kleur;
    }

    public void toonInfo() {
        System.out.println("Kenteken: " + kenteken);
        System.out.println("Kleur: " + kleur);
    }

    public static class Builder {

        private String kenteken = "KAAS";
        private String kleur = "onbekend";

        public Builder kenteken(String kenteken) {
            this.kenteken = kenteken;
            return this;
        }

        public Builder kleur(String kleur) {
            this.kleur = kleur;
            return this;
        }

        public Optional_EX_Car build() {
            return new Optional_EX_Car(this);
        }
    }
}

// Optional_EX_Car auto = new Optional_EX_Car.Builder()
//         .kenteken("AB123")
//         .kleur("rood")
//         .build();

// Of:

// Optional_EX_Car auto = new Optional_EX_Car.Builder()
//         .kenteken("AB123")
//         .build();

// auto.toonInfo();