# PYI058: generator-return-from-iter-method
from typing import Generator, Iterator

# Python baseline
class BadIter:
    def __iter__(self) -> Generator[int, None, None]:  # PYI058
        pass

class GoodIter:
    def __iter__(self) -> Iterator[int]:
        pass

# Cdef function - reported (rule checks methods in classes inside functions)
cdef void cdef_func():
    class LocalBadIter:
        def __iter__(self) -> Generator[int, None, None]:  # PYI058
            pass

    class LocalGoodIter:
        def __iter__(self) -> Iterator[int]:
            pass

# Cpdef function - not-applicable (closures inside cpdef functions not yet supported)
# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"

# Cdef class - reported
cdef class CdefBadIter:
    def __iter__(self) -> Generator[int, None, None]:  # PYI058
        pass

cdef class CdefGoodIter:
    def __iter__(self) -> Iterator[int]:
        pass
