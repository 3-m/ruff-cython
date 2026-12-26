# Binder-bearing expressions conservatively keep opaque references incomplete.


def comprehensions(values):
    raise ValueError, f"{[item for item in values]}"
    raise ValueError, f"{(lambda item: item)(1)}"


def generator_and_walrus(values):
    unused = 1  # not reported: the statements below hide what they bind
    raise ValueError, sum(item for item in values)
    raise ValueError, (count := len(values))
