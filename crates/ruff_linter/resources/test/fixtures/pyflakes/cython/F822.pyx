# F822: undefined-export
# not-applicable(cdef, cpdef, cdef class): rule scope "Checks for undefined names in `__all__`"

# Module-level __all__ with undefined name
x = 1
__all__ = ["x", "missing"]  # F822

# Baseline Python case: defined name in __all__
y = 2
__all__ = ["y"]

# Negative case: __all__ with only defined names
z = 3
__all__ = ["z", "y"]
