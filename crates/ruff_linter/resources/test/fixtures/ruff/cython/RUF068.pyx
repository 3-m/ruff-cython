# Python case - should fire
# not-applicable(cdef, cpdef, cdef class): rule scope "Detects duplicate elements in `__all__` definitions."
__all__ = [
    "DatabaseConnection",
    "Product",
    "User",
    "DatabaseConnection",  # RUF068
]

# Module-level with duplicates - should fire
__all__ += ["Item", "Item"]  # RUF068
