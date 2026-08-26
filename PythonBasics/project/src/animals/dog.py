"""Dog animal type."""
from .animal import Animal


class Dog(Animal):
    is_barking: bool = False
    barking_sound: str = "Woof"

    def __init__(self, name: str = "") -> None:
        super().__init__(name)
        self.sound = self.barking_sound  # sound is used by Animal.make_sound()

    def bark(self) -> str:
        return super().make_sound()
