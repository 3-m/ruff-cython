from pathlib import Path

# not-applicable(cdef): cython error "Syntax error in C variable declaration"
# not-applicable(cpdef): cython error "Syntax error in C variable declaration"

async def async_func():
    # Should trigger - blocking I/O
    p = Path("file.txt")
    exists = p.exists()  # ASYNC240
    
# Negative case - not async
def regular_func():
    p = Path("file.txt")
    exists = p.exists()


# Cython: cdef class with async method
cdef class PathClass:
    async def async_method(self):
        p = Path("file.txt")
        exists = p.exists()  # ASYNC240
