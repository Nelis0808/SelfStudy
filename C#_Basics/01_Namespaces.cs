// ============================================================================
// 01 — NAMESPACES
// ============================================================================
//
// Een namespace is een "map" voor je code, puur om naamsbotsingen te
// voorkomen en dingen logisch te groeperen. Als twee libraries allebei een
// class "Product" hebben, kun je ze nog steeds allebei gebruiken zolang ze
// in een verschillende namespace zitten: MijnShop.Product vs Boekhouding.Product.
//
// Je ziet in C# twee syntaxvormen. Ze doen HETZELFDE, alleen scheelt het
// een niveau van inspringing:

// namespace CSharpBasics.Tutorial
// {
//     // OUDE STIJL: met accolades. Alles wat binnen de { } staat hoort bij
//     // de namespace. Je zag dit veel in oudere codebases.
//     public class OudeStijlVoorbeeld
//     {
//         public string Beschrijving = "Ik zit in namespace CSharpBasics.Tutorial (oude stijl)";
//     }
// }

namespace CSharpBasics.Tutorials;
// NIEUWE STIJL (C# 10+, "file-scoped namespace"): geen accolades, gewoon een
// puntkomma. Alles in de REST VAN HET BESTAND hoort dan bij deze namespace.
// Dit is tegenwoordig de aanbevolen stijl omdat het een inspringingsniveau
// scheelt en de meeste bestanden toch maar één namespace hebben.
// LET OP: je kan dit maar 1x per bestand doen, en dan niks anders meer erna.

// Dit hoort dus ook bij CSharpBasics.Tutorials, zonder extra { }:
public class NieuweStijlVoorbeeld
{
    public string Beschrijving = "Ik zit ook in CSharpBasics.Tutorials (nieuwe stijl)";
}

// -----------------------------------------------------------------------
// Hoe gebruik je iets uit een andere namespace?
// -----------------------------------------------------------------------
// Stel je hebt: namespace CSharpBasics.Tutorial.Sub { class Ding {} }
// Dan kun je in een ander bestand/namespace ofwel:
//   1) de volledig gekwalificeerde naam gebruiken: CSharpBasics.Tutorial.Sub.Ding
//   2) of bovenaan het bestand "using CSharpBasics.Tutorial.Sub;" zetten,
//      en daarna gewoon "Ding" typen. Dit is verreweg het meest gebruikelijk.
// Zie 07_UsingImportsAndReferences.cs voor de volledige uitleg van "using".
//
// PRAKTISCH ADVIES: voor een klein leerproject als dit hoef je bijna niet
// na te denken over namespaces — één namespace voor je hele project is prima.
// Namespaces worden pas echt relevant zodra je met meerdere projecten of
// externe libraries werkt (zoals in je vorige, grote project, waar elke
// laag — Domain, Application, etc. — zijn eigen namespace had).

