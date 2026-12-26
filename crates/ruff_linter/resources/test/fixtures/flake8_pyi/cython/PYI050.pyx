# PYI050: no-return-argument-annotation-in-stub
from typing import Never, NoReturn

# Python baseline - reported
def py_func(arg: NoReturn):  # PYI050
    pass

def py_func_varargs(*args: NoReturn, **kwargs: NoReturn):  # PYI050
    pass

# Negative cases
def py_func_never(arg: Never):
    pass

def py_func_return() -> NoReturn:
    raise RuntimeError

# Cdef function - reported
cdef void cdef_func(arg: NoReturn):  # PYI050
    pass

cdef void cdef_func_never(arg: Never):
    pass

# Cpdef function - reported
cpdef void cpdef_func(arg: NoReturn):  # PYI050
    pass

cpdef void cpdef_func_never(arg: Never):
    pass

# Cdef class - reported for def, cdef and cpdef methods
cdef class Holder:
    def method(self, arg: NoReturn):  # PYI050
        pass

    cdef void cdef_method(self, arg: NoReturn):  # PYI050
        pass

    cpdef void cpdef_method(self, arg: NoReturn):  # PYI050
        pass

    def method_never(self, arg: Never):
        pass

    cdef void cdef_method_never(self, arg: Never):
        pass
