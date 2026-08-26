"""General configuration settings for the project."""

from dataclasses import dataclass

@dataclass
class Config:
	"""Application configuration with sensible development defaults."""

	verbose: bool = False
	debug: bool = False
	environment: str = "development"
	log_level: str = "INFO"
    