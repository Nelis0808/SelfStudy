"""Cat animal type."""
from .animal import Animal

JUMP_HEIGHT = 5


class Cat(Animal):
    height: int = 0

    def __init__(self, name: str = "") -> None:
        super().__init__(name)
        self.sound = "Meow"

    def _reset_height(self) -> None:
        """Private function: not meant to be accessed by other classes or files."""
        self.height = 0

    def jump(self) -> None:
        self.height += JUMP_HEIGHT
