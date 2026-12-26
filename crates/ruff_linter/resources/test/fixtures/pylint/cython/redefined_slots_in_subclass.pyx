# not-applicable(cdef, cpdef): rule scope "Checks for a re-defined slot in a subclass."
# PLW0244: Redefined slots in subclass

# Parent with __slots__
class Parent:
    __slots__ = ("a", "b")

# Child redefines slots
class Child(Parent):
    __slots__ = ("a",)  # PLW0244

# cdef function with inner class inheritance
cdef void cdef_with_slots():
    class ParentInner:
        __slots__ = ("a", "b")
    
    class ChildInner(ParentInner):
        __slots__ = ("a",)  # PLW0244
    pass

# cdef class with inner class inheritance - should fire
cdef class OuterClass:
    cdef object x
    
    def setup(self):
        class InnerParent:
            __slots__ = ("a",)
        
        class InnerChild(InnerParent):
            __slots__ = ("a",)  # PLW0244
        pass


