"""Extract a Cat or Dog class based on a name."""
from .cat import Cat
from .dog import Dog


def animal_retriever(animal: str) -> Cat | Dog:
    """Return a Cat or Dog instance, based on a string."""
    match animal.lower():
        case "cat":
            return Cat("Whiskers")
        case "dog":
            return Dog("Bodie")
        case _:
            raise NotImplementedError("Animal type not found")
