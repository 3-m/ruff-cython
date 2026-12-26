# N807: Dunder function name should not have extra underscores (module-level only)

# Python case: undocumented dunder at module level (should fire)
def __my_function__():  # N807
    pass

# Python case: documented module-level dunders are OK
def __getattr__(name):
    pass

def __dir__():
    pass

# Negative case: dunder in class is OK (different rule applies)
class MyClass:
    def __init__(self):
        pass

# cdef function at module level with dunder
cdef void __bad_dunder__():  # N807
    pass

cdef void __good_dunder():
    pass

cdef void good_dunder__():
    pass

# cpdef function at module level with dunder
cpdef int __bad_cpdef__():  # N807
    return 0

cpdef int __good_cpdef():
    return 0

# def methods in cdef class - test nested functions with dunder names
cdef class MyClass2:
    def init(self):
        pass
    
    def method(self):
        def __nested__():  # N807
            pass
        return 1
    
    def normal_method(self):
        pass

    # Dunder methods are allowed in an extension type, as in a class
    def __init__(self):
        pass

    cdef void __cdef_dunder__(self):
        pass


# The methods of a legacy `property` block are methods, not module-level functions.
cdef class WithProperty:
    cdef int _x

    property x:
        def __get__(self):
            return self._x

        def __set__(self, value):
            self._x = value

        def __del__(self):
            self._x = 0

    def method(self):
        def __nested__():  # N807
            pass


# The constructors and destructors of a C++ class are methods, not module-level functions.
cdef cppclass Counter:
    int n

    __init__(int start):
        this.n = start

    __dealloc__():
        pass

    void __nested_dunder__():
        pass


cdef extern from *:
    cdef cppclass Shape:
        __init__()
        __dealloc__()


# A C++ class does not exempt functions defined after it.
cdef void __after_cppclass__():  # N807
    pass
