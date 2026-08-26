"""General utilities for the project."""

from config import Config

def print_verbose(verbose: bool = Config.verbose, print_statement: str = "") -> None:
    """Print the statement only when verbose output is enabled."""
    if verbose:
        print(print_statement)
