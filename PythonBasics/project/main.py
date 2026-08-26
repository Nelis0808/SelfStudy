"""Example project of loading environment variables and using the animals package."""
import os

from dotenv import load_dotenv

from src.animals import animal_retriever

load_dotenv()
secret_key = os.getenv("SECRET_KEY")

if __name__ == "__main__":
    print(secret_key)

    animal = animal_retriever("cat")
    print(animal.make_sound())
