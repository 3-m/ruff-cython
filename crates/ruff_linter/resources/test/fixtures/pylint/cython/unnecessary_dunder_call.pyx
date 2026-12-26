# Unnecessary dunder call (should fire)
class MyClass:
    def __init__(self):
        pass
    def __str__(self):
        return "MyClass"

obj = MyClass()
obj.__init__()  # PLC2801
result = obj.__str__()  # PLC2801

# cdef function
cdef void cdef_func():
    obj = MyClass()
    obj.__init__()  # PLC2801

# cpdef function
cpdef cpdef_func():
    obj = MyClass()
    result = obj.__str__()  # PLC2801

# Cython: cdef class
cdef class CythonClass:
    def __init__(self):
        pass
    
    def use_dunder(self):
        self.__init__()  # PLC2801


cdef cppclass DefinedBase:
    int state

    __init__(int state):
        this.state = state


cdef cppclass Unrelated:
    __init__(int state):
        pass


cdef cppclass DefinedDerived(DefinedBase):
    __init__(int state):
        DefinedBase.__init__(state * 2)
        # Deliberately invalid Cython controls:
        obj.__init__()  # PLC2801
        Unrelated.__init__(state)  # PLC2801
        this.__len__()  # PLC2801
