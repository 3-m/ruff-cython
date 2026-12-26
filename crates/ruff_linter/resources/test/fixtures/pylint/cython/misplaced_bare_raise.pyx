# Cython construct tests
# not-applicable(cpdef): bare re-raise is valid in Cython C functions
# distutils: language = c++
from libcpp.vector cimport vector

cdef void test_cdef():
    if True:
        raise

cpdef void test_cpdef():
    if True:
        raise

cdef class TestClass:
    def method(self):
        if True:
            raise  # PLE0704

# A C function can re-raise the error set by a failing C-API call.
cdef int test_except_value() except -1:
    raise

cdef int test_except_question_value() except? -1:
    raise

cdef int test_except_star() except *:
    raise

cpdef int test_cpdef_default():
    raise

cdef int test_noexcept() noexcept:
    raise  # PLE0704

cdef int* test_pointer_noexcept() noexcept:
    raise  # PLE0704

ctypedef int IntAlias

cdef IntAlias test_typedef_noexcept() noexcept:
    raise  # PLE0704

cdef int test_except_plus() except +:
    raise

cdef class TestCClass:
    cdef int cdef_method(self):
        raise

    cpdef int cpdef_method(self):
        raise

cdef int test_nested_def():
    def nested():
        raise  # PLE0704
    raise

cdef int test_with_gil() except -1 nogil:
    with gil:
        raise

# Cython ignores `noexcept` for functions returning Python objects.
cdef object test_object_noexcept() noexcept:
    raise

cdef test_implicit_object_noexcept() noexcept:
    raise

cdef str test_str_noexcept() noexcept:
    raise

cdef class LocalObject:
    pass

cdef LocalObject test_extension_noexcept() noexcept:
    raise

cdef vector[int] test_templated_noexcept() noexcept:
    raise

# Test PLE0704: misplaced-bare-raise

# Bare raise outside exception handler - Wrong
def bad_func():
    if True:
        raise  # PLE0704

# Bare raise inside exception handler - Correct
def good_func():
    try:
        x = 1 / 0
    except ZeroDivisionError:
        print("error")
        raise  # Correct: re-raise caught exception

# Qualified and implicit-`int` C returns are C values, so `noexcept` stops propagation.
cdef const int const_int_noexcept() noexcept:
    raise  # PLE0704

cdef unsigned long unsigned_long_noexcept() noexcept:
    raise  # PLE0704
