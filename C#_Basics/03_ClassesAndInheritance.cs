namespace CSharpBasics.Tutorial;

// ============================================================================
// 03 — OVERERVING, `base`, CONSTRUCTORS
// ============================================================================

// De "ouder"-class (ook wel: basisklasse / superclass / parent class).
// `virtual` betekent: kind-classes MOGEN deze methode overschrijven.
// Zonder `virtual` kan een kind de methode niet met `override` aanpassen.
public class Animal
{
    public string Name { get; }
    protected int Energy { get; set; } // protected: ook toegankelijk voor kind-classes

    // Constructor van de basisklasse.
    public Animal(string name)
    {
        Name = name;
        Energy = 100;
        Console.WriteLine($"[Animal-constructor] {name} is aangemaakt.");
    }

    // Virtual VS override
    // Virtual = "deze methode mag overschreven worden door een kind-class"
    // Override = "ik vervang de implementatie van de ouder-class"
    public virtual string MakeSound()
    {
        return "...";
    }

    public void Sleep()
    {
        Energy += 20;
        Console.WriteLine($"{Name} slaapt. Energie nu: {Energy}");
    }
}

// ":" betekent hier "erft over van" (in andere talen soms "extends").
// Een Dog IS EEN Animal, plus extra eigen dingen.
public class Dog : Animal
{
    public string Breed { get; }

    // Een kind-constructor moet (indirect) de constructor van de ouder
    // aanroepen, want alleen de ouder weet hoe HIJ zichzelf initialiseert.
    // ": base(name)" stuurt "name" door naar de Animal-constructor hierboven.
    public Dog(string name, string breed) : base(name)
    {
        Breed = breed;
        Console.WriteLine($"[Dog-constructor] {name} ({breed}) is aangemaakt.");
    }

    // `override` = "ik vervang de implementatie van de ouder-versie".
    // Dit mag ALLEEN als de ouder-methode `virtual` (of `abstract`) is.
    public override string MakeSound()
    {
        return "Woef!";
    }

    public void Fetch()
    {
        // `base.` verwijst expliciet naar de IMPLEMENTATIE VAN DE OUDER,
        // ook al zou deze class die zelf overschrijven. Nuttig als je de
        // ouder-logica wilt HERGEBRUIKEN en er iets aan wilt TOEVOEGEN,
        // in plaats van hem volledig te vervangen.
        Energy -= 10; // mag: Energy is `protected`, Dog erft van Animal
        Console.WriteLine($"{Name} haalt het balletje op. Energie nu: {Energy}");
    }
}

public class Cat : Animal
{
    public Cat(string name) : base(name) { }

    public override string MakeSound() => "Miauw!";
}

// -----------------------------------------------------------------------
// ABSTRACT CLASSES: een basisklasse die je NOOIT direct mag instantiëren
// (geen "new Shape()"), bedoeld als sjabloon voor kind-classes.
// -----------------------------------------------------------------------
public abstract class Shape
{
    // `abstract` methode: GEEN implementatie hier, elke concrete kind-class
    // MOET deze zelf implementeren (verplicht override, in tegenstelling tot
    // `virtual` waar override optioneel is).
    public abstract double GetArea();

    // Een abstracte class kan best "gewone" (niet-abstracte) methodes hebben
    // die door alle kinderen gedeeld worden:
    public void PrintArea()
    {
        Console.WriteLine($"Oppervlakte: {GetArea():F2}");
    }
}

public class Circle : Shape
{
    public double Radius { get; }
    public Circle(double radius) => Radius = radius;

    public override double GetArea() => Math.PI * Radius * Radius;
}

// -----------------------------------------------------------------------
// INTERFACES: lijkt op abstract class, maar bevat GEEN eigen state/velden
// en (meestal) geen implementatie — puur een "contract": "als je dit
// interface implementeert, beloof je deze methodes te hebben."
// Een class kan van MAAR ÉÉN class erven, maar WEL meerdere interfaces
// implementeren. Conventie: interface-namen beginnen met een hoofdletter I.
// -----------------------------------------------------------------------
public interface IMovable
{
    void Move(int steps);
}

public class Robot : IMovable
{
    public void Move(int steps) => Console.WriteLine($"Robot beweegt {steps} stappen.");
}

// Kort: wanneer overerving (class : class) vs. interface?
// - Overerving: "is een soort van" + wil je GEDEELDE implementatie hergebruiken
//   (bv. Dog en Cat delen Sleep() van Animal).
// - Interface: puur een contract/afspraak, vaak gebruikt zodat verschillende,
//   ongerelateerde classes toch uitwisselbaar zijn (bv. IProductRepository in
//   je vorige project: de Application-laag hoeft niet te weten of het een
//   database, een file, of een in-memory lijst is — alleen dat het de
//   afgesproken methodes heeft).
