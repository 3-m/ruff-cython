def takes_flag(flag):
    return flag


cdef int cdef_takes_flag(bint flag):
    return flag


cpdef int cpdef_takes_flag(bint flag):
    return flag


# Python baseline
def python_baseline():
    takes_flag(True)  # FBT003
    takes_flag(False)  # FBT003


# Negative cases
def python_negative(obj):
    takes_flag(flag=True)
    takes_flag(1)
    takes_flag(None)
    obj.set_visible(True)
    obj.get("key", False)
    setattr(obj, "attr", True)


# Cython: calls to `cdef` and `cpdef` functions accept keyword arguments too
def call_c_functions():
    cdef_takes_flag(True)  # FBT003
    cpdef_takes_flag(False)  # FBT003


def call_c_functions_by_keyword():
    cdef_takes_flag(flag=True)
    cpdef_takes_flag(flag=False)


# Cython: boolean literals are reported in the bodies of C functions
cdef int cdef_function(obj):
    takes_flag(True)  # FBT003
    return cdef_takes_flag(False)  # FBT003


cpdef int cpdef_function(obj):
    takes_flag(True)  # FBT003
    return cdef_takes_flag(False)  # FBT003


# Negative cases in C functions
cdef int cdef_negative(obj):
    obj.append(True)
    return cdef_takes_flag(flag=True)


cpdef int cpdef_negative(obj):
    obj.append(True)
    return cdef_takes_flag(flag=True)


# Cython: a C expression isn't a boolean literal
def c_expressions():
    cdef bint ready = True
    takes_flag(ready)
    takes_flag(<bint>1)
    takes_flag(not ready)


cdef class Switch:
    cdef bint state

    def method(self):
        takes_flag(True)  # FBT003

    cdef int cdef_method(self):
        takes_flag(False)  # FBT003
        return cdef_takes_flag(True)  # FBT003

    cpdef int cpdef_method(self):
        takes_flag(True)  # FBT003
        return cdef_takes_flag(False)  # FBT003

    def negative(self, obj):
        takes_flag(flag=True)
        obj.set_state(True)


# Cython: compiler directives take their setting positionally
cimport cython
import cython as cy


@cython.boundscheck(False)
@cython.wraparound(False)
def directive_decorators(double[:] values):
    return values[0]


@cython.overflowcheck.fold(False)
cdef int cdef_directive_decorator(int value):
    return value


@cy.cdivision(True)
cpdef int cpdef_directive_decorator(int value):
    return value


def directive_context_manager(double[:] values):
    with cython.boundscheck(True):
        return values[0]


cdef class Directives:
    @cython.initializedcheck(False)
    cdef int cdef_method(self):
        with cy.wraparound(False):
            return 0

    @cython.binding(True)
    cpdef int cpdef_method(self):
        takes_flag(True)  # FBT003
        return 0


# Cython: only calls of the `cython` module are exempt
def directive_negative():
    takes_flag(cython.compiled)
    takes_flag(True)  # FBT003
