# Test FA102: future-required-type-annotation in Cython
# Fires when there are PEP 585 (list[...]) or PEP 604 (|) union syntax without future import
# gapcheck: --target-version py37

# Python baseline - should fire (PEP 604 union syntax)
def bar(x: list | str):  # FA102
    pass

# Python baseline - should fire (PEP 585 builtin generic syntax)
def baz(x: list[str]):  # FA102
    pass

# Python negative case - basic untyped parameter
def foo(x):  # OK
    pass

# Python negative case - old-style typing (doesn't require future import)
def old_style(x: str):  # OK
    pass

# not-applicable(cdef): Cython reads the annotations of a `cdef` signature as type declarations and never evaluates them or stores them in `__annotations__`
# not-applicable(cpdef): Cython reads the annotations of a `cpdef` signature as type declarations, and the `__annotations__` of its Python wrapper holds them as unevaluated strings

# Cython cdef function - not reported
cdef cython_cdef_func(x: list[int]):
    pass

# Cython cpdef function - not reported
cpdef cython_cpdef_func(x: list[int]):
    pass

# Cython cdef function - negative case (untyped)
cdef cython_cdef_untyped(x):  # OK
    pass

# Cython cdef class method
cdef class MyClass:
    def method(self, x: list[str]) -> None:  # FA102
        pass
    
    def method_old_style(self, x: str) -> None:  # OK
        pass
    
    cdef cdef_method(self, x: list[str]):  # not reported, see above
        pass
    
    cdef cdef_method_untyped(self, x):  # OK
        pass
    
    cpdef cpdef_method(self, x: list[str]):  # not reported, see above
        pass
    
    cpdef cpdef_method_untyped(self, x):  # OK
        pass
