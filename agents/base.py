"""
Base Agent — Abstract class for all AI agents.
"""
from abc import ABC, abstractmethod
from datetime import datetime
from core.database import Database


class BaseAgent(ABC):
    """Abstract base for all trading agents."""
    
    def __init__(self, name: str, db: Database = None):
        self.name = name
        self.db = db or Database()
        self.last_run: datetime = None
        self.status = "idle"
    
    @abstractmethod
    def run(self) -> dict:
        """Execute agent's main logic."""
        pass
    
    def log(self, action: str, status: str, data: dict = None):
        self.db.log_agent(self.name, action, status, data)
        self.last_run = datetime.now()
    
    def __repr__(self):
        return f"<Agent {self.name}: {self.status}>"
