# N801: Invalid class name (should use CapWords)
# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"

# Python case: snake_case class (should fire)
class my_class:  # N801
    pass

# Python case inside cdef function (should fire)
cdef void test():
    class my_inner_class:  # N801
        pass

# cdef class with invalid name (should fire)
cdef class invalid_cdef_class:  # N801
    pass

# cdef class with correct name (should not fire)
cdef class ValidCythonClass:
    pass

# Python case: CapWords class (should not fire)
class MyClass:
    pass

# Negative case: similar attribute with different name
class CorrectClass:
    pass

# Negative case: an extension type declared in C is named by its C definition
cdef extern from "Python.h":
    ctypedef class some_module.legacy_type [object PyLegacyObject]:
        pass
