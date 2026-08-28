using CSharpBasics.Tutorial;
using CSharpBasics.Tutorials;

// ============================================================================
// PROGRAM.CS — het instappunt van je applicatie
// ============================================================================
//
// Dit is "top-level statements" (C# 9+): geen expliciete
// "class Program { static void Main(string[] args) { ... } }" nodig, de
// compiler genereert die verborgen omheen voor je. Handig voor kleine
// programma's/scripts. Grotere/oudere projecten schrijven soms nog wel de
// volledige vorm uit — functioneel identiek.
//
// Run dit bestand met: dotnet run

Console.WriteLine("=== 02: Access modifiers & properties ===");
var account = new BankAccount("Jan", 100m);
account.Deposit(50m);
Console.WriteLine($"Saldo van {account.Owner}: {account.GetBalance()}");

var person = new Person("Mo", new DateTime(1998, 5, 20));
person.Age = 27; // gebruikt de property-setter mét validatie
Console.WriteLine(person.FullDescription);

Console.WriteLine();
Console.WriteLine("=== 03: Overerving, base, constructors ===");
var dog = new Dog("Rex", "Labrador");
var cat = new Cat("Milo");
Console.WriteLine($"{dog.Name} zegt: {dog.MakeSound()}");
Console.WriteLine($"{cat.Name} zegt: {cat.MakeSound()}");
dog.Fetch();  // gebruikt protected Energy van Animal + eigen logica
dog.Sleep();  // gebruikt de GEDEELDE methode van Animal, niet overschreven

var circle = new Circle(radius: 3);
circle.PrintArea(); // abstract method GetArea() wordt hier via override aangeroepen

Console.WriteLine();
Console.WriteLine("=== 04: Static ===");
var c1 = new Counter();
var c2 = new Counter();
c1.Increment();
c1.Increment();
c2.Increment();
Console.WriteLine($"c1 count (instance): {c1.GetCount()}");   // 2, eigen kopie
Console.WriteLine($"c2 count (instance): {c2.GetCount()}");   // 1, eigen kopie
Console.WriteLine($"Totaal ooit gemaakt (static): {Counter.GetTotalCreated()}"); // 2, gedeeld
Console.WriteLine($"MathHelpers.Square(5) = {MathHelpers.Square(5)}"); // geen 'new' nodig

Console.WriteLine();
Console.WriteLine("=== 05: List<T> vs Dictionary<K,V> ===");
CollectionsDemo.Run();

Console.WriteLine();
Console.WriteLine("=== 06: LINQ (list comprehension-equivalent) ===");
LinqDemo.Run();

Console.WriteLine();
Console.WriteLine("=== 07: using / imports ===");
UsingDemo.Run();

Console.WriteLine();
Console.WriteLine("Klaar! Lees de .cs bestanden in volgorde (01 t/m 07) voor de uitleg per onderwerp.");
