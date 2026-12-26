"""This is the module docstring."""  # ok in both modes

import os
from os import path
cimport cython
from libc.math cimport sqrt

__all__ = ["MY_CONSTANT"]  # ok
__version__ = "1.2.3"  # ok

MY_CONSTANT = 5  # RUF067
"""This is an important constant."""

os.environ["FOO"] = "1"  # RUF067


# Python baseline
def python_function():  # RUF067
    return 1


def __getattr__(name):  # ok
    return name


# cdef function
cdef int cdef_function():  # RUF067
    return 1


# cpdef function
cpdef int cpdef_function():  # RUF067
    return 2


# cdef class
cdef class Extension:  # RUF067
    cdef int value


# A C variable declaration is code too
cdef int counter  # RUF067


# Statements nested in a flagged statement aren't flagged again
if os.environ["FOO"] != "1":  # RUF067
    MY_CONSTANT = 4
