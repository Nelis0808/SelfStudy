public class Overload_EX_Car {
    private String kenteken;
    private String kleur;
    private Boolean engineOn;

    public Overload_EX_Car() {
        this.kenteken = "KAAS";
        this.kleur = "onbekend";
        this.engineOn = false;
    }

    public Overload_EX_Car(String kenteken, String kleur, Boolean engineOn) {
        this.kenteken = kenteken;
        this.kleur = kleur;
        this.engineOn = engineOn;
    }

    public Overload_EX_Car(String kenteken, Boolean engineOn) {
        this.kenteken = kenteken;
        this.kleur = "onbekend";
        this.engineOn = engineOn;
    }
    // Dit kan dus niet!
    // public Overload_EX_Car(String kleur) {
    //     this.kleur = kleur;
    // }
}

// new Overload_EX_Car("AB-123-CD", "rood");
// new Overload_EX_Car("AB-123-CD", "onbekend");
