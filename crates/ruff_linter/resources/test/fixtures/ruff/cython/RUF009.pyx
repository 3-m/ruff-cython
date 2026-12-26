# RUF009: function-call-in-dataclass-default-argument

from dataclasses import dataclass, field

def get_list():
    return []

def get_dict():
    return {}

# Python context: should trigger (function calls as defaults)
@dataclass
class PythonBad:
    data: list = get_list()  # RUF009
    mapping: dict = get_dict()  # RUF009

# Python context: should NOT trigger (field() with default_factory)
@dataclass
class PythonGood:
    data: list = field(default_factory=list)
    mapping: dict = field(default_factory=dict)

# cdef class: dataclass with function call defaults
@dataclass
cdef class CythonDataclass:
    x: list = get_list()  # RUF009
    y: dict = get_dict()  # RUF009

# No diagnostic: field() or no default
@dataclass
class NoError:
    correct: list = field(default_factory=list)
    no_default: list = None

# not-applicable(cdef): cython error "Cdef functions cannot take arbitrary decorators."
# not-applicable(cpdef): cython error "Cdef functions cannot take arbitrary decorators."
