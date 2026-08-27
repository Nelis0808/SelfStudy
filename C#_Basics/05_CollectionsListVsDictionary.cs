using System.Collections.Generic;

namespace CSharpBasics.Tutorial;

// ============================================================================
// 05 — List<T> VS Dictionary<TKey, TValue>: belangrijkste verschillen + functies
// ============================================================================

public static class CollectionsDemo
{
    public static void Run()
    {
        // ---------------------------------------------------------------
        // List<T>: geordende, GEÏNDEXEERDE reeks van waarden (index = 0,1,2,...).
        // Vergelijkbaar met een Python-list of JS-array.
        // ---------------------------------------------------------------
        var fruits = new List<string> { "Appel", "Banaan", "Kers" };

        fruits.Add("Druif");              // toevoegen aan het einde
        fruits.Insert(1, "Bosbes");       // invoegen op specifieke index
        fruits.Remove("Kers");            // verwijdert de EERSTE match op waarde
        fruits.RemoveAt(0);               // verwijdert op index
        bool heeftBanaan = fruits.Contains("Banaan"); // bevat de lijst deze waarde?
        int index = fruits.IndexOf("Druif");          // -1 als niet gevonden
        int aantal = fruits.Count;        // let op: .Count, GEEN .Length (dat is voor arrays: string[])
        string eerste = fruits[0];        // toegang via index, net als een array

        foreach (var fruit in fruits)
            Console.WriteLine($"Fruit: {fruit}");

        // ---------------------------------------------------------------
        // Dictionary<TKey, TValue>: KEY-VALUE paren, GEEN garantie op volgorde,
        // opzoeken via de key is zeer snel (hashtabel), niet via index.
        // Vergelijkbaar met een Python dict of JS object/Map.
        // ---------------------------------------------------------------
        var voorraad = new Dictionary<string, int>
        {
            ["Appel"] = 50,
            ["Banaan"] = 30,
        };

        voorraad["Kers"] = 100;           // toevoegen OF overschrijven via indexer
        voorraad["Appel"] += 5;           // bestaande waarde aanpassen

        // BELANGRIJK: voorraad["OnbekendeSleutel"] gooit een KeyNotFoundException
        // als de key niet bestaat! Gebruik daarom TryGetValue om dat veilig te checken:
        if (voorraad.TryGetValue("Peer", out int aantalPeren))
        {
            Console.WriteLine($"Peren op voorraad: {aantalPeren}");
        }
        else
        {
            Console.WriteLine("Geen 'Peer' in de voorraad.");
        }

        bool heeftKers = voorraad.ContainsKey("Kers"); // check op KEY
        voorraad.Remove("Banaan");                      // verwijderen via key

        // Itereren: elk element is een KeyValuePair<TKey, TValue>
        foreach (var kvp in voorraad)
            Console.WriteLine($"{kvp.Key} -> {kvp.Value} stuks");

        // Of alleen de keys/values:
        foreach (var key in voorraad.Keys) Console.WriteLine($"Key: {key}");
        foreach (var value in voorraad.Values) Console.WriteLine($"Value: {value}");
    }
}

// ---------------------------------------------------------------------------
// WANNEER List<T>, WANNEER Dictionary<K,V>?
// ---------------------------------------------------------------------------
// - Gebruik List<T> als:
//     * volgorde ertoe doet ("de eerste 3 klanten", "sorteer op datum")
//     * je vooral van begin tot eind doorheen wilt lopen
//     * je toegang wilt via POSITIE (de 3e in de rij), niet via een naam/ID
//
// - Gebruik Dictionary<TKey, TValue> als:
//     * je snel iets wilt OPZOEKEN via een unieke sleutel (bv. product-ID
//       -> Product, gebruikersnaam -> Gebruiker)
//     * volgorde niet (per se) belangrijk is
//     * je duplicaten van de KEY wilt voorkomen (keys zijn altijd uniek —
//       een tweede keer dezelfde key toevoegen via [] overschrijft de oude
//       waarde; via .Add() met een bestaande key krijg je juist een exception)
//
// Vuistregel: "Heb ik een natuurlijke, unieke 'naam' waarmee ik dingen wil
// opzoeken?" -> Dictionary. "Is het gewoon een rijtje dingen?" -> List.
//
// Bonus, minder vaak nodig maar goed om te weten:
// - HashSet<T>: zoals een Dictionary maar dan ALLEEN keys, geen waarde. Voor
//   "verzameling unieke dingen" + snel checken of iets erin zit.
// - Queue<T> / Stack<T>: FIFO / LIFO, voor als volgorde van VERWERKING
//   specifiek belangrijk is.
