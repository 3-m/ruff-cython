# not-applicable(cdef): cython error "import * only allowed at module level"
# not-applicable(cpdef): cython error "import * only allowed at module level"
# not-applicable(cdef class): cython error "import * only allowed at module level"

# F405: undefined-local-with-import-star-usage
# import * at module level, then use undefined name
from os import *

x = 1
print(path)  # F405
print(x)

# cdef function - cannot do import * here due to Cython restriction
cdef void cdef_func():
    # Cython doesn't allow import * inside functions
    pass

# Undefined name 'path' is reported here at module level even though accessed in cpdef
cpdef object cpdef_func():
    # Cython doesn't allow import * inside functions
    return path  # F405

# cdef class
cdef class MyClass:
    pass

# Cython builtins and Python builtins remain available when the bundled
# module does not declare a colliding name.
from cpython cimport *

cdef object use_builtins(object value):
    cdef int count = len(value)
    cdef double ratio = count
    cdef Py_ssize_t size = count
    return ratio + size

# `type` is re-exported through the bundled `cpython.type` include and must
# remain uncertain after the wildcard cimport.
type(1)  # F405

def use_type_in_nested_scope():
    return type  # F405

# An unrelated undefined name remains a wildcard-import diagnostic.
epoch  # F405

# A bundled module spelling without a table collision still cannot prove which
# module Cython imports, so this builtin does not produce an F405 diagnostic.
from posix.unistd cimport *

open

# `complex` is a Python builtin, but these bundled modules declare a C type with
# the same name, so the wildcard import keeps F405 conservative.
from cpython cimport *
complex  # F405

from libcpp.complex cimport *
complex  # F405

# An unknown Cython import leaves builtin names external and arbitrary names
# eligible for F405.
from project_types cimport *

len([])
unknown_name  # F405

# Negative case - no undefined names
def no_undefined():
    from os import path
    print(path)
