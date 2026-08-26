# Python Basics Project

A small example project for practicing Python fundamentals: environment variables,
package structure, inheritance, and pattern matching.

## Getting Started

1. Create and activate a virtual environment:
   ```
   python -m venv venv
   source venv/bin/activate   # Windows: venv\Scripts\activate
   ```
2. Install the project dependencies:
   ```
   pip install -r requirements.txt
   ```
3. Copy `.env` (or create your own) with a `SECRET_KEY` value.
4. Run the program from the project root:
   ```
   python main.py
   ```

## Project Structure

```
project/
├── src/
│   ├── __init__.py
│   ├── utils.py
│   └── animals/
│       ├── __init__.py     # animal_retriever() factory function
│       ├── animal.py       # base Animal class
│       ├── cat.py          # Cat(Animal)
│       └── dog.py          # Dog(Animal)
├── ignore_this_folder/     # demonstrates a folder excluded via .gitignore
├── main.py                 # entry point
├── requirements.txt
├── .env                    # SECRET_KEY (never committed, see .gitignore)
└── .gitignore
```

## License

This project is for personal study and practice.
