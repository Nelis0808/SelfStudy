# 00 — Project setup (VS Code)

## Wat is wat?

- **`CSharpBasics.csproj`** — het projectbestand. Dit vertelt de .NET-tooling:
  welk type project dit is (console app, library, web api, ...), welke
  .NET-versie je gebruikt, en welke NuGet-packages (externe libraries) je
  nodig hebt. Vergelijk het met `package.json` in Node.js of
  `requirements.txt` in Python, maar dan met wat meer compiler-instellingen.
- **`Program.cs`** — het instappunt van je programma. Hier begint de uitvoering.
- **`.cs` bestanden** — gewoon C#-broncode. De bestandsnaam hoeft technisch
  niet overeen te komen met een class-naam (in tegenstelling tot Java), maar
  het is wél de conventie: `Product.cs` bevat de `Product` class.
- **`bin/` en `obj/`** — gegenereerde map, output van de compiler. Nooit
  handmatig bewerken, mag je negeren/verwijderen (wordt opnieuw gemaakt).

## VS Code werkend krijgen

1. Installeer de **C# Dev Kit** extensie (van Microsoft) in VS Code.
2. Installeer de **.NET SDK** (niet alleen de "runtime") van
   https://dotnet.microsoft.com — dat geeft je het `dotnet` command.
3. Open de map met je `.csproj` bestand in VS Code (`File > Open Folder`).
4. Open een terminal in VS Code (`` Ctrl+` ``) en gebruik:

```bash
dotnet build      # compileert het project, checkt op fouten
dotnet run        # compileert (indien nodig) en voert Program.cs uit
dotnet watch run  # als build+run, maar herstart automatisch bij opslaan
```

Dat is het. Je hebt geen Visual Studio (de zware IDE) nodig — de C# Dev Kit
extensie + de `dotnet` CLI is voor leerdoeleinden precies genoeg, en is ook
hoe veel professionals tegenwoordig werken.

## Eén project vs. meerdere projecten (zoals je grote project had)

Een enkel `.csproj` bestand = één "project" = compileert tot één `.dll` of
`.exe`. Een "solution" (`.sln` bestand) is een verzameling van meerdere
projecten die samen bijvoorbeeld een app vormen (bijv. Domain, Application,
Infrastructure, Api zoals in je vorige project). Dat is bedoeld om grote
codebases in lagen op te splitsen — heel nuttig op een gegeven moment, maar
compleet overbodig als je de basis nog aan het leren bent. Deze tutorial is
bewust **één simpel project**, geen solution met meerdere `.csproj`'s.

## Leesvolgorde van deze tutorial

Elk bestand is een "hoofdstuk", genummerd. Lees ze in volgorde, run
`Program.cs` (die roept elk hoofdstuk na elkaar aan), en lees de comments
in de code — die zijn de eigenlijke uitleg.

1. `01_Namespaces.cs`
2. `02_AccessModifiers.cs` — public/private/internal + properties (getters/setters)
3. `03_ClassesAndInheritance.cs` — overerving, `base`, constructors
4. `04_Static.cs` — static, wanneer wel/niet
5. `05_CollectionsListVsDictionary.cs` — List<T> vs Dictionary<K,V>
6. `06_LinqAndListComprehension.cs` — LINQ = C#'s "list comprehension"
7. `07_UsingImportsAndReferences.cs` — imports/`using`, packages toevoegen
8. `Program.cs` — instappunt, roept alles aan
