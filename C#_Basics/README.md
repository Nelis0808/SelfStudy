# C# Basics — gerichte tutorial (VS Code)

Een klein, single-project console-app die specifiek de onderwerpen behandelt
die verwarrend zijn als je de absolute basis van C# al kent, maar nog niet
gewend bent aan hoe C#-code er in de praktijk uitziet.

**Overgeslagen (ken je al):** basis-syntax, arithmetic, `this`, `void`.

**Behandeld, één hoofdstuk per bestand:**

| Bestand | Onderwerp |
|---|---|
| `00_ProjectSetup.md` | Project opzetten & runnen in VS Code |
| `01_Namespaces.cs` | Namespaces (oude vs. nieuwe syntax) |
| `02_AccessModifiers.cs` | public / private / internal / protected + properties (getters/setters) |
| `03_ClassesAndInheritance.cs` | Overerving, `base`, constructors, abstract classes, interfaces |
| `04_Static.cs` | `static`: wat het is, wanneer wel/niet gebruiken |
| `05_CollectionsListVsDictionary.cs` | List<T> vs Dictionary<K,V> + belangrijkste functies |
| `06_LinqAndListComprehension.cs` | LINQ = C#'s antwoord op list comprehension |
| `07_UsingImportsAndReferences.cs` | `using` (imports), NuGet packages, project references |
| `Program.cs` | Instappunt — roept alle hoofdstukken na elkaar aan |

## Snelstart

```bash
# In de map met CSharpBasics.csproj:
dotnet run
```

Lees daarna de bestanden 01 t/m 07 in volgorde — de uitleg staat in de
code-comments, niet in losse tekst, zodat je meteen ziet WAAR in de code
elk concept van toepassing is.

## Waarom dit anders is dan je vorige project

Je vorige project (InventoryApi) was een realistische, gelaagde
enterprise-architectuur (Domain/Application/Infrastructure/Api, Entity
Framework, dependency injection, repositories). Dat is waardevol om ooit
naartoe te groeien, maar bevat tegelijk zoveel concepten door elkaar dat het
moeilijk is om te zien welk stukje code welk concept demonstreert. Deze
tutorial isoleert bewust elk concept in zijn eigen bestand, met een minimale,
op zichzelf staande console-app zonder database, zonder web-framework, en
zonder meerdere projecten.
