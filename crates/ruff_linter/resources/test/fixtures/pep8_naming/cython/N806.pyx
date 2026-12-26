# N806: Non-lowercase variable in function (should use snake_case)

# Python case: CamelCase variable (should fire)
def function():
    MyVar = 1  # N806
    AnotherBadVar = 2  # N806

# Python case: correct lowercase (should not fire)
def correct_function():
    my_var = 1
    another_var = 2

# Negative case: even leading underscores must be lowercase
def func_with_private():
    _private_var = 1

# cdef function with bad variable names - should fire
cdef int cdef_function():
    cdef int MyVar = 1  # N806
    cdef int AnotherBad = 2  # N806
    return MyVar + AnotherBad

# cpdef function with bad variable names - should fire
cpdef int cpdef_function():
    cdef int CamelCase = 5  # N806
    return CamelCase

# cdef function inside a cdef class with bad variable names - should fire
cdef class MyClass:
    cdef int class_method(self):
        cdef int BadName = 10  # N806
        return BadName
    
    cpdef int cpdef_method(self):
        cdef int LocalVar = 20  # N806
        return LocalVar

# Every declarator of a declaration is checked
cdef int multiple_declarators():
    cdef int ok_a, BadB  # N806
    cdef int lower = 0
    return ok_a + BadB + lower

# An assignment to an untyped local in a cdef function is checked like one in a def function
cdef int untyped_local():
    UntypedLocal = 1  # N806
    return UntypedLocal


# Function pointers are variables, even though their declarators contain parameters.
cdef void callbacks():
    cdef int (*BadCallback)(int)  # N806
    cdef int (*good_callback)(int)
