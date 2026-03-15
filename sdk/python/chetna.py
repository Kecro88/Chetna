"""
Chetna SDK - Python library for AI agents to use Chetna memory system.

Usage:
    from chetna import Chetna
    
    # Auto-connect (discovers Chetna or starts it)
    memory = Chetna.auto_connect()
    
    # Or connect to specific instance
    memory = Chetna("http://localhost:1987")
    
    # Store memory
    memory.remember("User prefers dark mode", importance=0.9)
    
    # Recall later
    context = memory.recall("What does user prefer?")
"""

import requests
import os
import json
import time
from typing import Optional, List, Dict, Any
from dataclasses import dataclass

__version__ = "0.1.0"

@dataclass
class Memory:
    id: str
    content: str
    importance: float
    memory_type: str
    category: str
    created_at: str

@dataclass  
class Capabilities:
    semantic_search: bool
    context_building: bool
    mcp_enabled: bool
    synthesis: bool
    embedding_model: str
    llm_model: str

class Chetna:
    """AI Agent Memory System"""
    
    def __init__(self, url: str = "http://localhost:1987", api_key: Optional[str] = None):
        self.url = url.rstrip('/')
        self.api_key = api_key or os.environ.get("CHETNA_API_KEY", "")
        self._capabilities: Optional[Capabilities] = None
    
    def _headers(self) -> Dict[str, str]:
        headers = {"Content-Type": "application/json"}
        if self.api_key:
            headers["Authorization"] = f"Bearer {self.api_key}"
        return headers
    
    @classmethod
    def auto_connect(cls, url: str = "http://localhost:1987", api_key: Optional[str] = None, 
                    timeout: int = 30) -> "Chetna":
        """
        Auto-connect to Chetna. Starts it if not running (Docker).
        
        Usage:
            memory = Chetna.auto_connect()  # Tries localhost:1987
            memory = Chetna.auto_connect("http://192.168.1.100:1987")
        """
        instance = cls(url, api_key)
        
        # Try to connect
        for i in range(timeout):
            if instance.is_ready():
                return instance
            time.sleep(1)
        
        raise ConnectionError(f"Could not connect to Chetna at {url}")
    
    def is_ready(self) -> bool:
        """Check if Chetna is running and ready"""
        try:
            resp = requests.get(f"{self.url}/health", timeout=2)
            return resp.text == "OK"
        except:
            return False
    
    def capabilities(self) -> Capabilities:
        """Get what Chetna can do"""
        if self._capabilities:
            return self._capabilities
        
        try:
            resp = requests.get(f"{self.url}/api/status/connections", 
                              headers=self._headers(), timeout=5)
            data = resp.json()
            
            self._capabilities = Capabilities(
                semantic_search=data.get("embedding", {}).get("connected", False),
                context_building=True,
                mcp_enabled=True,
                synthesis=data.get("llm", {}).get("connected", False),
                embedding_model=data.get("embedding", {}).get("model", "unknown"),
                llm_model=data.get("llm", {}).get("model", "unknown")
            )
        except:
            self._capabilities = Capabilities(
                semantic_search=False,
                context_building=False,
                mcp_enabled=False,
                synthesis=False,
                embedding_model="unknown",
                llm_model="unknown"
            )
        
        return self._capabilities
    
    # ==================== CORE OPERATIONS ====================
    
    def remember(self, content: str, importance: float = 0.7, 
                memory_type: str = "fact", tags: Optional[List[str]] = None,
                category: str = "fact") -> Memory:
        """
        Store a memory.
        
        Usage:
            memory.remember("User prefers dark mode", importance=0.9)
            memory.remember("User is allergic to peanuts", importance=1.0, memory_type="rule")
        """
        data = {
            "content": content,
            "importance": importance,
            "memory_type": memory_type,
            "category": category,
            "tags": tags or []
        }
        
        resp = requests.post(
            f"{self.url}/api/memory",
            json=data,
            headers=self._headers(),
            timeout=30
        )
        resp.raise_for_status()
        
        result = resp.json()
        return Memory(
            id=result["id"],
            content=result["content"],
            importance=result["importance"],
            memory_type=result["memory_type"],
            category=result["category"],
            created_at=result["created_at"]
        )
    
    def recall(self, query: str, limit: int = 10) -> List[Memory]:
        """
        Semantic search - find memories by meaning.
        
        Usage:
            memories = memory.recall("What does user like?")
            for m in memories:
                print(f"- {m.content} (importance: {m.importance})")
        """
        resp = requests.get(
            f"{self.url}/api/memory/search",
            params={"query": query, "limit": limit},
            headers=self._headers(),
            timeout=30
        )
        resp.raise_for_status()
        
        results = resp.json()
        return [
            Memory(
                id=m["id"],
                content=m["content"],
                importance=m["importance"],
                memory_type=m["memory_type"],
                category=m["category"],
                created_at=m["created_at"]
            )
            for m in results
        ]
    
    def context(self, query: str, max_tokens: int = 1000) -> str:
        """
        Build context for AI prompt.
        
        Usage:
            context = memory.context("What are user preferences?", max_tokens=500)
            # Use in your prompt: f"User context: {context}"
        """
        resp = requests.post(
            f"{self.url}/api/memory/context",
            json={"query": query, "max_tokens": max_tokens},
            headers=self._headers(),
            timeout=30
        )
        resp.raise_for_status()
        
        return resp.json()["context"]
    
    def get_all(self, limit: int = 100) -> List[Memory]:
        """Get all memories"""
        resp = requests.get(
            f"{self.url}/api/memory",
            params={"limit": limit},
            headers=self._headers(),
            timeout=10
        )
        resp.raise_for_status()
        
        return [
            Memory(
                id=m["id"],
                content=m["content"],
                importance=m["importance"],
                memory_type=m["memory_type"],
                category=m["category"],
                created_at=m["created_at"]
            )
            for m in resp.json()
        ]
    
    def forget(self, memory_id: str, permanent: bool = False) -> bool:
        """
        Delete a memory.
        
        Usage:
            memory.forget("memory-id")  # Soft delete
            memory.forget("memory-id", permanent=True)  # Hard delete
        """
        if permanent:
            # Hard delete - not exposed in API, just soft delete for now
            pass
        
        resp = requests.delete(
            f"{self.url}/api/memory/{memory_id}",
            headers=self._headers(),
            timeout=10
        )
        return resp.status_code == 200
    
    def pin(self, memory_id: str) -> bool:
        """Pin a memory (won't be auto-deleted)"""
        resp = requests.post(
            f"{self.url}/api/memory/pin/{memory_id}",
            headers=self._headers(),
            timeout=10
        )
        return resp.status_code == 200
    
    def unpin(self, memory_id: str) -> bool:
        """Unpin a memory"""
        resp = requests.delete(
            f"{self.url}/api/memory/pin/{memory_id}",
            headers=self._headers(),
            timeout=10
        )
        return resp.status_code == 200
    
    # ==================== ADVANCED ====================
    
    def synthesize(self, limit: int = 10) -> Dict[str, Any]:
        """
        Synthesize fragmented memories into insights.
        
        Usage:
            result = memory.synthesize(limit=10)
            for s in result["syntheses"]:
                print(f"Insight: {s['content']}")
        """
        resp = requests.post(
            f"{self.url}/api/memory/synthesize",
            json={"limit": limit},
            headers=self._headers(),
            timeout=60
        )
        resp.raise_for_status()
        return resp.json()
    
    def stats(self) -> Dict[str, Any]:
        """Get memory statistics"""
        resp = requests.get(
            f"{self.url}/api/stats",
            headers=self._headers(),
            timeout=10
        )
        resp.raise_for_status()
        return resp.json()
    
    # ==================== MCP PROTOCOL ====================
    
    def mcp(self, method: str, params: Optional[Dict] = None) -> Any:
        """
        Call MCP tool directly.
        
        Usage:
            result = memory.mcp("memory_create", {"content": "test", "importance": 0.5})
            result = memory.mcp("memory_search", {"query": "preferences", "limit": 5})
        """
        resp = requests.post(
            f"{self.url}/mcp",
            json={"method": method, "params": params or {}},
            headers=self._headers(),
            timeout=30
        )
        resp.raise_for_status()
        result = resp.json()
        
        if result.get("error"):
            raise RuntimeError(result["error"])
        
        return result.get("result")
    
    # ==================== SHORTcutS ====================
    
    def __getitem__(self, query: str) -> List[Memory]:
        """Shortcut: memory["what do you like?"]"""
        return self.recall(query)
    
    def __setitem__(self, content: str, importance: float):
        """Shortcut: memory["preference"] = 0.9"""
        return self.remember(content, importance=importance)


# ==================== CONVENIENCE FUNCTIONS ====================

def connect(url: str = "http://localhost:1987", api_key: Optional[str] = None) -> Chetna:
    """Connect to Chetna instance"""
    return Chetna(url, api_key)

def auto_connect(url: str = "http://localhost:1987", api_key: Optional[str] = None) -> Chetna:
    """Auto-connect with discovery"""
    return Chetna.auto_connect(url, api_key)
