namespace CSharpBasics.Tutorial;

// ============================================================================
// 04 — STATIC: wat is het, en wanneer gebruik je het wel/niet?
// ============================================================================
//
// `static` betekent: dit hoort bij de CLASS ZELF, niet bij een specifiek
// OBJECT (instance) van die class.
//
// Zonder static: elk object heeft zijn EIGEN kopie van een veld/property.
// Met static: er is precies ÉÉN gedeelde kopie, ongeacht hoeveel objects
// (of zelfs nul objects) je maakt.

public class Counter
{
    // Instance-veld: elke Counter heeft zijn EIGEN _count.
    private int _count;

    // Static-veld: gedeeld door ALLE Counters samen. Er bestaat er maar één.
    private static int _totalCountersCreated;

    public Counter()
    {
        _totalCountersCreated++; // telt hoeveel Counter-objecten er OOIT gemaakt zijn
    }

    public void Increment() => _count++;
    public int GetCount() => _count;

    // static methode: hoort bij de class, niet bij een instance. Je roept
    // hem aan als Counter.GetTotalCreated(), NIET als mijnCounter.GetTotalCreated().
    // Binnen een static methode heb je GEEN toegang tot instance-members
    // (zoals _count) omdat er geen specifiek object is om ze bij op te zoeken.
    public static int GetTotalCreated() => _totalCountersCreated;
}

// -----------------------------------------------------------------------
// static class: een class die ALLEEN static members mag bevatten. Je kan er
// nooit een instance van maken (geen "new" mogelijk). Typisch voor
// "hulpfuncties" die geen state nodig hebben.
// -----------------------------------------------------------------------
public static class MathHelpers
{
    public static int Square(int x) => x * x;

    public static bool IsEven(int x) => x % 2 == 0;
}

// Voorbeeld van gebruik (zie ook Program.cs):
//   int result = MathHelpers.Square(5);       // geen "new MathHelpers()" nodig!
//   Console.WriteLine(Counter.GetTotalCreated());

// -----------------------------------------------------------------------
// WANNEER GEBRUIK JE STATIC WEL?
// -----------------------------------------------------------------------
// - Pure "utility"/helper-functies zonder eigen state: gegeven dezelfde
//   input, altijd dezelfde output, geen afhankelijkheid van "welk object".
//   Bijvoorbeeld: Math.Sqrt(), string.IsNullOrEmpty(), jouw MathHelpers hierboven.
// - Constanten die voor de hele applicatie hetzelfde zijn: `public const
//   double Pi = 3.14159;` (const is impliciet static-achtig).
// - Een echte, bewuste "er is er maar precies één van"-situatie (zeldzaam,
//   en zelfs dan is het "Singleton pattern" via DI vaak een beter idee dan
//   een ruwe static class, zie hieronder).
// - De `Main` methode van je programma (die is per definitie static — er
//   is nog geen enkel object aangemaakt op het moment dat je programma start).
//
// -----------------------------------------------------------------------
// WANNEER MOET JE STATIC VERMIJDEN?
// -----------------------------------------------------------------------
// - Zodra een class STATE bijhoudt die per "situatie"/"gebruiker"/"request"
//   zou moeten verschillen. Static state wordt GEDEELD door je hele
//   programma — in een webserver die tegelijk meerdere gebruikers bedient
//   kan dat betekenen dat gebruiker A per ongeluk data van gebruiker B ziet.
//   Dit is een van de klassieke bronnen van bugs die alleen "soms, willekeurig"
//   optreden (race conditions).
// - Als je de class ooit wilt kunnen VERVANGEN/MOCKEN in tests. Static
//   methodes kun je niet "even stiekem vervangen door een neppe versie"
//   tijdens het testen zoals je dat met interfaces/objecten wel kan (zie
//   IProductRepository in je vorige project — daarom was dat een interface
//   met een instance-implementatie, GEEN static class, ondanks dat het in de
//   praktijk vaak maar één implementatie had). Dit is de hoofdreden waarom
//   professionele codebases in de praktijk terughoudend zijn met static
//   voor "logica met gevolgen" (database-toegang, services, etc.) en het
//   voornamelijk reserveren voor kleine, stateless helpers.
// - Static velden leven zolang je PROGRAMMA leeft (niet zolang een object
//   leeft) — dat kan onbedoeld geheugen vasthouden ("memory leak") als je
//   er bijvoorbeeld een groeiende lijst van maakt en nooit leegmaakt.
//
// VUISTREGEL: "Zou het een probleem zijn als dit gedeeld wordt door
// letterlijk alles, overal, voor altijd, en ik het niet kan vervangen in een
// test?" Zo ja -> geen static. Zo nee (bv. een simpele berekening) -> static
// is prima en vaak zelfs de duidelijkere keuze.
