# B033: duplicate-value
# This rule checks for duplicate items in set literals

# Python case from doc - should fire
{1, 2, 3, 1}  # B033

# Cython case: simple duplicate in set
{1, 2, 3, 2}  # B033

# Cython case: string duplicates in set
{"a", "b", "a"}  # B033

# Cython case: in cdef function
cdef void test_dup():
    s = {"x", "y", "x"}  # B033

# Cython case: mixed C-compatible values
{1.0, 2.0, 1.0}  # B033

# Cython case: in cpdef function
cpdef void cpdef_dup():
    s = {"a", "b", "a"}  # B033

# Cython case: in cdef class
cdef class SetContainer:
    cdef make_set(self):
        return {"a", "b", "c", "a"}  # B033

# Valid sets - should NOT fire
{1, 2, 3}
{"x", "y", "z"}
{1, 2.0, 3}  # different types
