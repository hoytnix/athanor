from setuptools import setup, find_packages

setup(
    name="athanor",
    version="0.1.0",
    packages=find_packages(),
    install_requires=[
        "click",
        "rich",
        "textual",
        "google-genai",
        "pydantic",
        "PyYAML",
        "watchdog",
        "pathspec",
        "gitpython",
        "patchiest",
    ],
    entry_points={
        "console_scripts": [
            "athanor=athanor.athanor:dev",
        ],
    },
    description="Athanor: The Legislator of Will and sovereign AI cockpit.",
    author="Master Alchemist",
)
