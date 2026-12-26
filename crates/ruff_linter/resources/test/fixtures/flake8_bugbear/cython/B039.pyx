# B039: mutable ContextVar default
from contextvars import ContextVar

# Python case: mutable default
cv: ContextVar[list] = ContextVar("cv", default=[])  # B039

# Cython cdef function context
cdef void test_b039():
    # Should fire: mutable default
    cv1: ContextVar[list] = ContextVar("cv1", default=[])  # B039
    cv2: ContextVar[dict] = ContextVar("cv2", default={})  # B039
    
    # Should not fire: immutable default
    cv3: ContextVar[tuple] = ContextVar("cv3", default=())
    cv4: ContextVar[int] = ContextVar("cv4", default=42)

# Cython cpdef function
cpdef void cpdef_test_b039():
    cv: ContextVar[list] = ContextVar("cv", default=[])  # B039

cdef class MyClass:
    def setup(self):
        # Should fire in methods too
        self.cv = ContextVar("cv", default=[])  # B039
