"""Base Animal class shared by all concrete animal types."""


class Animal:
    name: str
    sound: str

    def __init__(self, name: str = "") -> None:
        self.name = name

    def make_sound(self) -> str:
        """Return the sound this animal makes, as a sentence."""
        return f"{self.name} says: {self.sound}"
