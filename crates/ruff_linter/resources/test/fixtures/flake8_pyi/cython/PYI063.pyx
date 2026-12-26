# PYI063: Pep484StylePositionalOnlyParameter
# Use / instead of __arg style

# Python baseline: should fire
def foo(__x: int) -> None:  # PYI063
    pass

# Python baseline: should NOT fire
def bar(x: int, /) -> None:
    pass

# not-applicable(cdef, cpdef): the rule asks for PEP 570 `/` syntax, which Cython rejects in `cdef` and `cpdef` signatures ("Expected ')', found '/'")

# cdef function: not reported, there is no `/` to move to
cdef void cython_func(__y: int):
    pass

# cpdef function: not reported
cpdef int another_func(__z: int):
    return __z + 1

cdef class MyClass:
    # cdef method: not reported
    cdef void method_cdef(self, __a: int):
        pass

    # def method inside cdef class: should fire
    def method_def(self, __b: int) -> None:  # PYI063
        pass

# Negative case: correct positional-only syntax
def negative_case(x: int, /) -> None:
    pass
