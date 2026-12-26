# Python baseline: reimplemented container builtin
from dataclasses import dataclass, field

@dataclass
class Foo:
    bar: list = field(default_factory=lambda: [])  # PIE807
    baz: dict = field(default_factory=lambda: {})  # PIE807

# Negative: using actual builtins
@dataclass
class FooFixed:
    bar: list = field(default_factory=list)
    baz: dict = field(default_factory=dict)

# cdef function
cdef object cdef_fn():
    # Using lambda instead of list (should fire)
    return (lambda: [])()  # PIE807

# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"

# cdef class: using lambda instead of list/dict builtins
cdef class CythonClass:
    cdef object items
    
    def __init__(self):
        # Using lambda instead of list (should fire)
        self.items = (lambda: [])()  # PIE807

    def get_dict(self):
        return (lambda: {})()  # PIE807

