# cython: language_level=3
import cython
from datetime import datetime
from time import time

# B007: unused-loop-control
# B008: function-call-in-default-argument
# B015: useless-comparison
# B020: for-loop-variable-overrides-iterator
# B023: loop-variable-in-closure

# Python: B008 - function call in default
def default_mutable(value=time()):  # B008
    return value

# Python: B008 - should NOT report (not function call)
def default_ok(value=None):
    return value


# cdef function: B008 - function call in default
cdef int b008_cdef(value=time()):  # B008
    return len(value) if hasattr(value, '__len__') else 0

cdef int b008_cdef_ok(value=None):  # OK - no function call
    return 0

# No diagnostic: a `double` parameter holds a C value, so `time()` is converted once at
# definition time and nothing mutable is shared.
cdef void b008_cdef_c_type_ok(double t=time()):
    pass

# No diagnostic: in `cdef` and `cpdef` signatures, a Python-style annotation naming a Cython type
# also declares a C parameter.
cdef void b008_cdef_cython_annotation_ok(t: cython.double = time()):
    pass

cpdef void b008_cpdef_cython_annotation_ok(t: cython.double = time()):
    pass

# A `cython.object` annotation is still a Python object.
cdef void b008_cdef_cython_object_annotation(value: cython.object = time()):  # B008
    pass

# No diagnostic: the builtin `float` annotation is the C type `double` in a `cdef` signature.
cdef void b008_cdef_float_annotation_ok(t: float = time()):
    pass

# A builtin object type annotation is a Python object, so the call is reported.
cdef void b008_cdef_list_annotation(value: list = time()):  # B008
    pass

# A union annotation is always a Python object.
cdef void b008_cdef_union_annotation(value: list | None = time()):  # B008
    pass

# An extension type declared in this file is a Python object.
cdef class B008Box:
    pass

cdef object b008_cdef_extension_type_annotation(value: B008Box = B008Box()):  # B008
    return value

# An `object` parameter holds a Python object, so the call is still reported.
cdef void b008_cdef_object_type(object value=time()):  # B008
    pass


# cpdef function: B008 - function call in default
cpdef int b008_cpdef(value=time()):  # B008
    return len(value) if hasattr(value, '__len__') else 0

cpdef int b008_cpdef_ok(value=None):  # OK - no function call
    return 0


# Python: B015 - useless comparison
def b015_check():
    x = 5
    x == x  # B015
    x is x  # B015

def b015_ok():
    x = 5
    y = 6
    x == y  # B015


# cdef function: B015
cdef void b015_cdef():
    cdef int x = 5
    x == x  # B015
    x is x  # B015

cdef void b015_cdef_ok():
    cdef int x = 5
    cdef int y = 6
    x == y  # B015


# cpdef function: B015
cpdef void b015_cpdef():
    cdef int x = 5
    x == x  # B015
    x is x  # B015

cpdef void b015_cpdef_ok():
    cdef int x = 5
    cdef int y = 6
    x == y  # B015


# Python: B007 - unused loop control
def b007_check():
    for index in range(3):  # B007
        pass

def b007_ok():
    for i in range(3):
        print(i)


# cdef function: B007
cdef int b007_cdef():
    for index in range(3):  # B007
        pass
    return 0

cdef int b007_cdef_ok():
    for i in range(3):  # B007
        pass
    return i


# cpdef function: B007
cpdef int b007_cpdef():
    for index in range(3):  # B007
        pass
    return 0

cpdef int b007_cpdef_ok():
    for i in range(3):  # B007
        pass
    return i


# Python: B020 - loop variable overrides iterator
def b020_check():
    items = [1, 2, 3]
    for items in items:  # B020, B007
        pass

def b020_ok():
    items = [1, 2, 3]
    for item in items:  # B007
        pass


# cdef function: B020
cdef void b020_cdef():
    cdef list values = [1, 2, 3]
    for values in values:  # B020, B007
        pass

cdef void b020_cdef_ok():
    cdef list values = [1, 2, 3]
    for val in values:  # B007
        pass


# cpdef function: B020
cpdef void b020_cpdef():
    cdef list values = [1, 2, 3]
    for values in values:  # B020, B007
        pass

cpdef void b020_cpdef_ok():
    cdef list values = [1, 2, 3]
    for val in values:  # B007
        pass


# Python: B023 - loop variable in closure
def b023_check():
    functions = []
    for index in range(3):
        functions.append(lambda: index)  # B023
    return functions

def b023_ok():
    functions = []
    for index in range(3):
        functions.append(lambda x=index: x)  # OK - captured with default
    return functions


# cdef function: B023
# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"
cdef list b023_cdef():
    cdef list functions = []
    for index in range(3):
        functions.append(lambda: index)  # B023
    return functions

cdef list b023_cdef_ok():
    cdef list functions = []
    for index in range(3):
        functions.append(lambda x=index: x)  # OK - captured with default
    return functions


# cdef class cases
cdef class TestClass:
    # B008 in cdef class method
    def method_with_b008(self, value=time()):  # B008
        return value

    def method_with_b008_ok(self, value=None):
        return value

    # B007 in cdef class method
    def method_with_b007(self):
        for index in range(3):  # B007
            pass

    def method_with_b007_ok(self):
        for i in range(3):  # B007
            pass
        return i

    # B015 in cdef class method
    def method_with_b015(self):
        cdef int x = 5
        x == x  # B015

    # B020 in cdef class method
    def method_with_b020(self):
        cdef list values = [1, 2, 3]
        for values in values:  # B020, B007
            pass

    # B023 in cdef class method
    def method_with_b023(self):
        functions = []
        for index in range(3):
            functions.append(lambda: index)  # B023
        return functions
