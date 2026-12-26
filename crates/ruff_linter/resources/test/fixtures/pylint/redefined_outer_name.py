from __future__ import annotations

import os
from typing import TYPE_CHECKING
import sys as system
from json import loads

import pytest

if TYPE_CHECKING:
    from collections import OrderedDict

CONSTANT = 1
_ = 2


def helper():
    pass


class Klass:
    attr = 1

    def method(self, os):  # PLW0621
        attr = 2  # Class attributes are not module-level names.
        return os, attr


def parameters(Klass, *system, keyword=None, **loads):  # PLW0621 (x3)
    return Klass, system, keyword, loads


def local_bindings():
    import os  # PLW0621
    helper = 1  # PLW0621
    CONSTANT: int = 2  # PLW0621
    for loads in range(3):  # PLW0621
        pass
    with open("file") as system:  # PLW0621
        pass
    try:
        pass
    except ValueError as Klass:  # PLW0621
        pass
    return os, helper, CONSTANT


def reported_once():
    helper = 1  # PLW0621
    helper = 2
    return helper


def nested_definitions():
    def helper():  # PLW0621
        pass

    class Klass:  # PLW0621
        pass

    return helper, Klass


def defined_later(LATER):  # PLW0621
    return LATER


async def coroutine(os):  # PLW0621
    return os


# Not reported.


def uses_global():
    global CONSTANT
    CONSTANT = 3


def comprehension_and_lambda():
    return [os for os in range(3)], lambda loads: loads


def nested_function_shadows_local():
    local = 1

    def inner(local):
        return local

    return inner, local


def runtime_import_of_type_checking_name():
    from collections import OrderedDict

    return OrderedDict


def dummy(_):
    return _


def future_import(annotations):
    return annotations


@pytest.fixture
def database():
    return 1


def test_uses_fixture(database):
    assert database


def test_shadows_fixture_locally():
    database = 2
    assert database


LATER = 2
