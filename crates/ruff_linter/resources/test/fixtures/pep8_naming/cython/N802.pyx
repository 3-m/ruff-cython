# N802: Invalid function name (should use snake_case)

# Python case: CamelCase function (should fire)
def MyFunction():  # N802
    pass

# Python case inside cdef function (should fire)
cdef void outer():
    def MyInnerFunc():  # N802
        pass

# cdef function with invalid name (should fire)
cdef void InvalidName():  # N802
    pass

# cpdef function with invalid name (should fire)
cpdef str GetValue():  # N802
    return "test"

# Python case: correct snake_case (should not fire)
def my_function():
    pass

# Negative case: leading underscores OK
def _private_func():
    pass

# cdef function with correct name (should not fire)
cdef void correct_function():
    pass

# cpdef function with correct name (should not fire)
cpdef int another_good_func():
    return 1

# cdef class method with invalid name (in def method, also reported)
cdef class TestClass:
    def BadMethod(self):  # N802
        pass

    cdef int BadCdefMethod(self):  # N802
        return 0

    cpdef int BadCpdefMethod(self):  # N802
        return 0

    cdef int good_cdef_method(self):
        return 0


cdef class BaseOverride:
    cpdef int BadVtableName(self, int a, int b, int c, int d, int e, int f):  # N802
        return 0


cdef class DerivedOverride(BaseOverride):
    cpdef int BadVtableName(self, int a, int b, int c, int d, int e, int f):
        return 1  # no diagnostic


# A module prototype names our own function, just like a definition.
cdef int BAD_PROTOTYPE(int x)  # N802


# Locally declared foreign functions keep their C names.
def local_prototype():
    cdef extern from *:
        int FOREIGN_FUNCTION(int x)  # no diagnostic
