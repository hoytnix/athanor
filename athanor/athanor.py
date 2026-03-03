import asyncio
import os
import sys
import yaml
from pathlib import Path
from typing import Dict, Any, Optional

# --- MONKEY PATCH FOR PYTHON 3.14 DISTUTILS REMOVAL ---
try:
    import distutils
except ImportError:
    try:
        import setuptools.dist 
    except ImportError:
        pass 

import click
from pydantic import BaseModel, Field
from rich.console import Group
from rich.table import Table
from rich.text import Text
from google import genai
from google.genai import types

from textual import work
from textual.app import App, ComposeResult
from textual.containers import Horizontal
from textual.widgets import Header, Input, RichLog, Static

# Import the native protocol from the internal sub-package
from patchiest import Patchiest, PatchiestProtocol


# --- Configuration & Stats ---

class AthanorConfig(BaseModel):
    gemini_api_key: Optional[str] = Field(None)
    default_model: str = "gemini-3.1-pro-preview-customtools"

AthanorConfig.model_rebuild()

def load_config() -> AthanorConfig:
    for f in ["athanor.yaml", "athanor.yml"]:
        if os.path.exists(f):
            return AthanorConfig(**yaml.safe_load(Path(f).read_text()))
    return AthanorConfig()

def calculate_cost(i: int, o: int) -> float:
    ir = 2.0/1e6 if i <= 200000 else 4.0/1e6
    or_ = 12.0/1e6 if o <= 200000 else 18.0/1e6
    return (i * ir) + (o * or_)


# --- TUI Layout & Management ---

class ForgeUI(App):
    CSS = """
    #main-container {
        height: 1fr;
    }
    #logs {
        width: 1fr;
        height: 1fr;
        border: solid cyan;
    }
    #oracle {
        width: 2fr;
        height: 1fr;
        border: solid orange;
    }
    #prompt {
        dock: bottom;
        border: solid green;
    }
    """

    def __init__(self, config: AthanorConfig, directory: str):
        super().__init__()
        self.config = config
        self.directory = os.path.abspath(directory)
        self.client = genai.Client(api_key=config.gemini_api_key, http_options={'api_version': 'v1alpha'})
        self.system_prompt = f"Agentic Alchemist. Issue Dialectic Actions. Protocol: {PatchiestProtocol.json_schema()}"

    def compose(self) -> ComposeResult:
        yield Header(show_clock=True)
        with Horizontal(id="main-container"):
            yield RichLog(id="logs", highlight=True, markup=True)
            yield RichLog(id="oracle", highlight=True, markup=True)
        yield Input(placeholder="🔮 Enter Intent", id="prompt")

    def on_mount(self) -> None:
        self.title = f"ATHANOR CORE | FORGE ACTIVE | {self.directory}"
        self.log_msg("Athanor logs initialized.")
        self.query_one("#oracle", RichLog).write(Text("Awaiting intent...", style="dim"))
        self.query_one("#prompt", Input).focus()

    def log_msg(self, msg: str) -> None:
        self.query_one("#logs", RichLog).write(msg)

    @work(exclusive=True, thread=True)
    def process_intent(self, prompt: str) -> None:
        oracle = self.query_one("#oracle", RichLog)
        oracle.clear()
        
        self.log_msg(f"Consulting Oracle: {prompt[:30]}...")
        
        def list_files():
            import pathspec
            self.log_msg("Action: Listing files natively...")
            
            lines = []
            if Path(".gitignore").exists():
                with open(".gitignore", "r") as f:
                    lines = f.readlines()
            
            # Always exclude .git and __pycache__ even if not in gitignore
            lines.extend([".git/", "__pycache__/"])
            spec = pathspec.PathSpec.from_lines('gitwildmatch', lines)
            
            all_files = [str(p) for p in Path(".").rglob("*")]
            allowed_files = [f for f in all_files if not spec.match_file(f)]
            
            return "\n".join(allowed_files)

        def read_file(path: str):
            self.log_msg(f"Action: Reading file -> {path}")
            return Path(path).read_text()

        def transmute(payload: Dict[str, Any]):
            try:
                action = PatchiestProtocol.validate_python(payload)
                self.log_msg(f"Action: Mutating codebase -> {action.action}")
                return Patchiest.apply(action)
            except Exception as e:
                self.log_msg(f"ERROR: Protocol violation -> {e}")
                return f"PROTOCOL_VIOLATION: {e}"

        try:
            chat = self.client.chats.create(
                model=self.config.default_model, 
                config=types.GenerateContentConfig(
                    system_instruction=self.system_prompt, 
                    tools=[list_files, read_file, transmute]
                )
            )
            response = chat.send_message(prompt)
            usage = response.usage_metadata
            cost = calculate_cost(usage.prompt_token_count, usage.candidates_token_count)
            
            stats = Table(box=None)
            stats.add_row(f"IN: {usage.prompt_token_count}", f"OUT: {usage.candidates_token_count}", f"COST: ${cost:,.6f}")
            
            oracle.write(Group(Text(response.text or "Complete.", style="white"), stats))
            self.log_msg(f"Success. Cost: ${cost:,.6f}")
        except Exception as e: 
            self.log_msg(f"ERROR: {str(e)}")

    def on_input_submitted(self, event: Input.Submitted) -> None:
        prompt = event.value.strip()
        if prompt.lower() in ["exit", "quit"]:
            self.exit()
            return

        if prompt:
            self.process_intent(prompt)
        
        # Keep placeholder visible, clear input
        event.input.value = ""


@click.command()
@click.option("--dir", "directory", default=".")
def dev(directory):
    config = load_config()
    if not config.gemini_api_key: config.gemini_api_key = os.getenv("GOOGLE_API_KEY")
    os.chdir(directory)
    app = ForgeUI(config, directory)
    app.run()


if __name__ == "__main__": 
    dev()