# Test C420: unnecessary-dict-comprehension-for-iterable

# Python cases - should fire
x = [1, 2, 3]
{n: None for n in x}  # C420
{n: 1 for n in x}  # C420

# Cython with typed container - should fire
cdef list typed_list = [1, 2, 3]
{n: None for n in typed_list}  # C420
{n: 1 for n in typed_list}  # C420

# Cython in function context
cdef void process():
    cdef list data = [1, 2, 3]
    result = {n: None for n in data}  # C420

# cpdef function context
cpdef dict cpdef_process():
    cdef list cpdef_data = [1, 2, 3]
    return {n: 1 for n in cpdef_data}  # C420

# cdef class with dict comprehension
cdef class DataProcessor:
    def process(self):
        items = [1, 2, 3]
        return {n: None for n in items}  # C420

# No false negative - value depends on key (should not fire)
{n: n for n in x}

# No false negative - with condition (should not fire)
{n: 1 for n in x if n > 1}

# Counted comprehensions cannot be rewritten as `dict.fromkeys`.
def counted_dict_comprehension(limit):
    {n: None for n from 0 <= n < limit}  # no diagnostic
