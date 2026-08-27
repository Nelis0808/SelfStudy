namespace CSharpBasics.Tutorial;

// ============================================================================
// 02 — PUBLIC / PRIVATE / INTERNAL (+ protected) EN PROPERTIES (GETTERS/SETTERS)
// ============================================================================

// -----------------------------------------------------------------------
// TOEGANGSNIVEAUS (access modifiers)
// -----------------------------------------------------------------------
// Deze bepalen WIE de member (veld/methode/property/class) mag zien en gebruiken.
//
//   public     -> iedereen, overal (elke class, elk project dat naar dit
//                 project verwijst)
//   private    -> ALLEEN code binnen dezelfde class. Dit is de DEFAULT voor
//                 members als je niks zet.
//   internal   -> iedereen binnen hetzelfde PROJECT (dezelfde .csproj /
//                 "assembly"), maar NIET zichtbaar voor andere projecten die
//                 naar dit project verwijzen. Handig voor "interne
//                 hulpklassen" die je niet als publieke API wilt aanbieden.
//   protected  -> alleen deze class EN classes die ervan overerven (zie
//                 hoofdstuk 3 over overerving).
//   protected internal -> protected OF internal (union van de twee)
//   private protected  -> protected ÉN internal (intersectie, zeldzaam)
//
// VUISTREGEL: begin altijd zo streng mogelijk (private), en maak iets pas
// public/internal als je een goede reden hebt om het van buitenaf
// aanspreekbaar te maken. Dit heet "encapsulation" (inkapseling): hoe minder
// er van buitenaf aan de binnenkant van je class kan komen, hoe minder er
// per ongeluk kapot kan.

public class BankAccount
{
    // private veld: puur intern, niemand van buiten kan dit direct lezen/zetten.
    // Conventie: private velden krijgen vaak een underscore-prefix: _balance.
    private decimal _balance;

    // internal: zichtbaar voor andere classes in DIT project, maar als je dit
    // project als library aan iemand anders zou geven, zien zij dit niet.
    internal string InternalAuditNote = "Alleen zichtbaar binnen dit project";

    // public: de officiële, naar buiten toe aangeboden functionaliteit.
    public string Owner { get; }

    public BankAccount(string owner, decimal startBalance)
    {
        Owner = owner;
        _balance = startBalance;
    }

    // public methode die het private veld op een GECONTROLEERDE manier
    // laat aanpassen (in plaats van iedereen toegang geven tot _balance
    // en dus de kans dat iemand er -500 van maakt zonder logica).
    public void Deposit(decimal amount)
    {
        if (amount <= 0) throw new ArgumentException("Bedrag moet positief zijn.");
        _balance += amount;
    }

    public decimal GetBalance() => _balance; // expression-bodied method, zelfde als { return _balance; }
}


// -----------------------------------------------------------------------
// PROPERTIES = C#'s ingebouwde manier van "getters en setters"
// -----------------------------------------------------------------------
// In talen als Java schrijf je vaak zelf getName()/setName(...) methodes.
// C# heeft hier native syntax-suiker voor: PROPERTIES. Ze ZIEN eruit als een
// veld van buitenaf, maar zijn eigenlijk get/set-methodes onder de motorkap.

public class Person
{
    // 1) AUTO-PROPERTY: de simpelste vorm. De compiler genereert automatisch
    //    een verborgen private veld erachter. Gebruik dit als je geen
    //    extra logica nodig hebt bij het lezen/zetten.
    public string FirstName { get; set; } = "";

    // 2) READ-ONLY PROPERTY (van buiten): "get" is public, "set" is private.
    //    Van buiten de class kun je dus WEL lezen, maar NIET zetten.
    //    Alleen code binnen deze class (bv. de constructor) kan het zetten.
    //    Dit is de C#-manier van "een echte getter zonder setter".
    public DateTime BirthDate { get; private set; }

    // 3) PROPERTY MET EIGEN LOGICA (dit is het equivalent van een
    //    handgeschreven getName()/setName() in andere talen):
    private int _age;
    public int Age
    {
        get => _age;
        set
        {
            if (value < 0)
                throw new ArgumentOutOfRangeException(nameof(value), "Leeftijd kan niet negatief zijn.");
            _age = value;
        }
    }

    // 4) COMPUTED PROPERTY: geen backing field nodig, berekent iedere keer
    //    opnieuw als je hem opvraagt. Alleen een "get", geen "set" mogelijk.
    public string FullDescription => $"{FirstName}, {Age} jaar";
    //   ^ dit is een expression-bodied property: kort voor
    //     public string FullDescription { get { return $"..."; } }

    public Person(string firstName, DateTime birthDate)
    {
        FirstName = firstName;
        BirthDate = birthDate; // mag: we zitten IN de class, private set is hier toegankelijk
    }
}

// WANNEER GEBRUIK JE WAT?
// - Simpel veld dat vrij leesbaar/schrijfbaar mag zijn -> auto-property { get; set; }
// - Waarde die van buiten alleen leesbaar mag zijn, intern wel aanpasbaar
//   -> { get; private set; }
// - Je moet VALIDEREN of iets BEREKENEN bij het zetten/lezen -> volledige
//   property met eigen get/set body
// - Puur afgeleide waarde, nooit los in te stellen -> expression-bodied
//   property (alleen get)
//
// In je vorige (grote) project zag je dit letterlijk terug in Product.cs:
// alle properties hadden "{ get; private set; }" zodat je van buitenaf wel
// kon LEZEN (product.Name), maar niet zomaar kon SCHRIJVEN (product.Name = "x"
// zou een compiler-fout geven) — je moest door een methode heen die validatie
// deed. Dat is precies optie 2 hierboven, in het echt toegepast.
