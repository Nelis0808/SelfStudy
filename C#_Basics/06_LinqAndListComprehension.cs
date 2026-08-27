using System.Linq;
using System.Collections.Generic;

namespace CSharpBasics.Tutorial;

// ============================================================================
// 06 — HEEFT C# "LIST COMPREHENSION"? -> LINQ
// ============================================================================
//
// C# heeft geen syntax die er precies zo uitziet als Python's
// [x*2 for x in range(10) if x % 2 == 0], maar het heeft iets dat
// FUNCTIONEEL HETZELFDE (en eigenlijk nog krachtiger) doet: LINQ
// (Language Integrated Query). Je "using System.Linq;" nodig hebt bovenaan
// je bestand om deze methodes te kunnen gebruiken op List<T>, arrays, etc.
//
// LINQ heeft twee schrijfstijlen die 100% hetzelfde resultaat geven:
//   1) Method-syntax (verreweg het meest gebruikt in de praktijk)
//   2) Query-syntax (leest meer als SQL, ziet er meer uit als Python comprehension)

public static class LinqDemo
{
    public static void Run()
    {
        var getallen = new List<int> { 1, 2, 3, 4, 5, 6, 7, 8, 9, 10 };

        // -----------------------------------------------------------
        // Python: [x for x in getallen if x % 2 == 0]
        // -----------------------------------------------------------

        // 1) Method-syntax (met lambda's, "x => ..."):
        List<int> evenGetallenA = getallen.Where(x => x % 2 == 0).ToList();

        // 2) Query-syntax (bijna letterlijk als een list comprehension te lezen):
        List<int> evenGetallenB =
            (from x in getallen
             where x % 2 == 0
             select x).ToList();

        // -----------------------------------------------------------
        // Python: [x * 2 for x in getallen]        (=map/transform)
        // -----------------------------------------------------------
        List<int> verdubbeld = getallen.Select(x => x * 2).ToList();
        //                              ^^^^^^ Select = "transformeer elk element"
        //                                     (heet in andere talen vaak "map")

        // -----------------------------------------------------------
        // Python: [x * 2 for x in getallen if x % 2 == 0]  (combinatie)
        // -----------------------------------------------------------
        List<int> evenEnVerdubbeld = getallen
            .Where(x => x % 2 == 0)
            .Select(x => x * 2)
            .ToList();
        // LET OP: LINQ-methodes zijn "lazy" (worden pas echt uitgevoerd
        // zodra je itereert of .ToList()/.ToArray()/.Count() etc. aanroept).
        // Ketenen zoals hierboven is de normale, idiomatische stijl in C#.

        Console.WriteLine(string.Join(", ", evenEnVerdubbeld)); // -> 4, 8, 12, 16, 20

        // -----------------------------------------------------------
        // Andere veelgebruikte LINQ-methodes (het "belangrijkste rijtje"):
        // -----------------------------------------------------------
        int som = getallen.Sum();                          // optellen
        double gemiddelde = getallen.Average();             // gemiddelde
        int max = getallen.Max();
        int min = getallen.Min();
        int aantalGroterDan5 = getallen.Count(x => x > 5);  // Count MET voorwaarde
        bool alleGroterDan0 = getallen.All(x => x > 0);     // geldt dit voor ALLEMAAL?
        bool minstensEenBovende9 = getallen.Any(x => x > 9);// geldt dit voor MINSTENS EEN?
        int eersteEven = getallen.First(x => x % 2 == 0);   // eerste match (exception als geen match)
        int? eersteBoven100 = getallen.FirstOrDefault(x => x > 100); // null/0 ipv exception als geen match
        List<int> gesorteerd = getallen.OrderByDescending(x => x).ToList(); // sorteren

        // Werkt ook prima op eigen classes, niet alleen op int/string:
        var personen = new List<Person>
        {
            new("Anna", new DateTime(1995, 1, 1)) { Age = 30 },
            new("Bas", new DateTime(1988, 1, 1)) { Age = 37 },
            new("Cas", new DateTime(2001, 1, 1)) { Age = 24 },
        };

        List<string> namenBoven25 = personen
            .Where(p => p.Age > 25)
            .Select(p => p.FirstName)
            .OrderBy(naam => naam)
            .ToList();

        Console.WriteLine(string.Join(", ", namenBoven25)); // -> Anna, Bas
    }
}

// SAMENVATTING: als je in Python/JS zou reiken naar een list comprehension of
// .map()/.filter()/.reduce(), reik je in C# naar LINQ:
//   filter    -> .Where(x => ...)
//   map       -> .Select(x => ...)
//   reduce    -> .Aggregate(...) (minder vaak nodig; vaak volstaat .Sum()/.Count())
//   sorted    -> .OrderBy(...) / .OrderByDescending(...)
//   any/all   -> .Any(...) / .All(...)
// En je sluit een LINQ-keten meestal af met .ToList() of .ToArray() om het
// resultaat "vast te zetten" in een echte collectie.
