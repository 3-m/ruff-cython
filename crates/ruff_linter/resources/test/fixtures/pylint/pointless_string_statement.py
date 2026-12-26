"""Module docstring."""

import os

CONSTANT = 1
"""Attribute docstring after a module-level assignment."""

annotated: int = 2
"""Attribute docstring after an annotated assignment."""

if os.name == "nt":
    PLATFORM = "windows"
    """Attribute docstring in a module-level conditional."""

"Pointless string at module level."  # PLW0105


def function():
    """Function docstring."""
    "Pointless string in a function body."  # PLW0105
    value = 1
    "Pointless string after an assignment in a function."  # PLW0105
    return value


class Class:
    """Class docstring."""

    attribute = 1
    """Attribute docstring."""

    "Pointless string in a class body."  # PLW0105

    def method(self):
        """Method docstring."""
        if self:
            "Pointless string in a nested block."  # PLW0105


# Only plain string literals are string statements; other literals are reported by `B018`.
def other_literals(value):
    f"{value}"
    b"bytes"
    ...
    return value


"Implicitly " "concatenated."  # PLW0105
