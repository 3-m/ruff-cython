# B911: batched without explicit strict (requires Python 3.13+)
import itertools

# Python case
result = itertools.batched(range(10), 3)  # B911

# Cython context
cdef void test_b911_cdef():
    # Should fire: no strict param
    iter1 = itertools.batched(range(10), 3)  # B911
    
    # Should not fire: has explicit strict
    iter2 = itertools.batched(range(10), 3, strict=True)
    iter3 = itertools.batched(range(10), 3, strict=False)

cpdef void test_b911_cpdef():
    # Should fire: no strict param
    iter4 = itertools.batched(range(10), 3)  # B911
    
    # Should not fire: has explicit strict
    iter5 = itertools.batched(range(10), 3, strict=True)
    
cdef class MyClass:
    def process(self):
        # Should fire
        result = itertools.batched(range(5), 2)  # B911
