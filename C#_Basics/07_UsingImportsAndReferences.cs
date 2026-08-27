// ============================================================================
// 07 — "using" (IMPORTS) EN NUGET PACKAGES/PROJECT REFERENCES
// ============================================================================
//
// `using` bovenaan een bestand is C#'s equivalent van Python's `import` of
// JavaScript's `import ... from ...`. Het zegt: "ik wil de namespace X
// gebruiken zonder steeds de volledige naam te hoeven typen."

using System;                  // basis: Console, DateTime, String, etc.
using System.Collections.Generic; // List<T>, Dictionary<K,V>, ...
using System.Linq;             // .Where(), .Select(), etc. (zie hoofdstuk 6)

// Zonder "using System;" zou je overal "System.Console.WriteLine(...)"
// moeten schrijven in plaats van gewoon "Console.WriteLine(...)".

namespace CSharpBasics.Tutorial;

public static class UsingDemo
{
    public static void Run()
    {
        // Dankzij "using System;" hoeven we niet "System.Console" te schrijven:
        Console.WriteLine("using System; actief -> Console werkt zonder prefix");

        // Zonder de using zou dit ook werken, want de VOLLEDIGE naam werkt altijd:
        System.Console.WriteLine("Volledige naam werkt ook altijd, using of niet.");
    }
}

// -----------------------------------------------------------------------
// "GLOBAL USINGS" (modern, C# 10+)
// -----------------------------------------------------------------------
// Als <ImplicitUsings>enable</ImplicitUsings> in je .csproj staat (zie
// CSharpBasics.csproj — staat er standaard bij nieuwe projecten), genereert
// de compiler automatisch een verborgen bestand met de meest voorkomende
// "using System;" etc., zodat je die niet overal handmatig hoeft te zetten.
// Dat verklaart waarom sommige simpele voorbeelden zonder ENIGE "using"
// bovenaan toch werken.
//
// Je kan zelf ook een eigen "global using" definiëren (bv. in een los
// bestand GlobalUsings.cs): "global using System.Linq;" -> dan geldt die
// using voor ALLE .cs bestanden in het hele project, niet alleen dit ene.
// Handig om herhaling te verminderen in grotere projecten.

// -----------------------------------------------------------------------
// EXTERNE LIBRARIES TOEVOEGEN: NUGET PACKAGES
// -----------------------------------------------------------------------
// NuGet is de package manager van .NET (vergelijkbaar met npm voor
// JavaScript of pip voor Python). Een package toevoegen doe je zo:
//
//   dotnet add package Newtonsoft.Json
//
// Dit voegt een regel toe aan je .csproj, bijvoorbeeld:
//
//   <ItemGroup>
//     <PackageReference Include="Newtonsoft.Json" Version="13.0.3" />
//   </ItemGroup>
//
// Daarna kun je gewoon "using Newtonsoft.Json;" bovenaan je bestand zetten
// en de classes van die library gebruiken, alsof het je eigen code was.
//
// In je vorige (grote) project zag je dit bijvoorbeeld voor Entity
// Framework Core: "Microsoft.EntityFrameworkCore" is ook zo'n NuGet package.

// -----------------------------------------------------------------------
// EIGEN PROJECTEN AAN ELKAAR KOPPELEN ("project references")
// -----------------------------------------------------------------------
// Als je (zoals in je grote project) MEERDERE .csproj-bestanden hebt die
// elkaar gebruiken (bv. de Api-laag gebruikt de Domain-laag), koppel je ze
// via een "project reference", niet via NuGet:
//
//   dotnet add reference ../InventoryApi.Domain/InventoryApi.Domain.csproj
//
// Dit voegt in de .csproj toe:
//
//   <ItemGroup>
//     <ProjectReference Include="..\InventoryApi.Domain\InventoryApi.Domain.csproj" />
//   </ItemGroup>
//
// Pas DAARNA kun je in de Api-laag "using InventoryApi.Domain.Entities;"
// zetten en bijvoorbeeld de Product-class gebruiken. Zonder die reference
// bestaat die namespace voor dit project simpelweg niet.
//
// Voor DEZE tutorial (één simpel project) heb je dit allemaal niet nodig —
// maar nu weet je wat het was toen je het tegenkwam in je vorige project.
