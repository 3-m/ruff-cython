# Method doesn't use self
class Example:
    def static_method(self):  # PLR6301
        return 42

    def uses_self(self):
        return self.__class__.__name__

# Cdef class with cdef method not using self
cdef class CythonExample1:
    cdef unused_cdef_method(self):  # PLR6301
        return 42

    def uses_self(self):
        return self.__class__.__name__

# Cdef class with cpdef method not using self
cdef class CythonExample2:
    cpdef unused_cpdef_method(self):  # PLR6301
        return 42

    def uses_self(self):
        return self.__class__.__name__

# Cdef class with regular method not using self
cdef class CythonExample3:
    def static_method(self):  # PLR6301
        return 42

    def uses_self(self):
        return self.__class__.__name__

# A `cdef` or `cpdef` method of a class with a base class may override a method in the base
# class's vtable, which `@typing.override` can't mark, so only the base class is reported.
cdef class CythonBase:
    cdef int value(self):  # PLR6301
        return 0

cdef class CythonDerived(CythonBase):
    cdef int value(self):
        return 42

    cpdef int other(self):
        return 1

# Methods that use `self` or are stubs aren't reported.
cdef class CythonUsesSelf:
    cdef int count

    cdef int get_count(self):
        return self.count

    cpdef int stub(self):
        ...

    cdef int not_implemented(self):
        raise NotImplementedError
