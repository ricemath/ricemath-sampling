# In plain words, part 1

The website shows each text on the page of its function. The formulas, units and limits are in
[functions.md](../functions.md).

### alias_weights_from_float

**In plain words:** Turns a list of fractional weights into whole-number weights that keep their proportions. Use it to prepare odds, such as shares of a prize pool, before you build a fast lookup table yourself. Small and large number types give the same result.

### alias_build_float

**In plain words:** Builds a ready lookup table for weighted picks straight from fractional weights. Use it when you hold raw odds, such as shop sales shares, and want one call that also does the conversion.

### poisson

**In plain words:** Counts how many events happen in a fixed stretch of time when you know the average. Use it for things like calls reaching a help desk in an hour. The answer is a whole number and it changes with each draw.

### binomial

**In plain words:** Counts how many tries succeed out of a fixed number of tries that each have the same chance. Use it for things like how many of 100 parts pass a check. The chance must be a fraction from zero to one.

### hypergeometric

**In plain words:** Counts how many marked items you get when you take some items from a group and keep none back. Use it for things like red balls in a hand drawn from a bag. It differs from the repeated-try count because nothing is put back.

### multinomial

**In plain words:** Splits a fixed number of tries over several outcomes, each with its own weight, and gives a count for each outcome. Use it for things like sorting 500 survey answers into the answer choices.

### dirichlet

**In plain words:** Gives a random split of one whole into parts that add up to one. Use it to make random shares, such as how a budget is shared over several teams. Each entry you give sets how big its share tends to be.

### fisher_f

**In plain words:** Gives a random number for the ratio of two spreads, each taken from its own sample. Use it to test how such a ratio behaves, for example when you compare the scatter of two machines. Swapping the two inputs turns the result upside down.

### normal_truncated

**In plain words:** Gives a bell-curve random number that is forced to stay inside a chosen range. Use it when a value such as a sensor error cannot go beyond known limits. It works on the standard bell curve, centered on zero.

### normal_between

**In plain words:** Gives a bell-curve random number with the centre and the spread that you choose, and keeps it inside a range. Use it for things like body heights that must stay between two limits. It is the version of the standard one with your own centre.

### latin_hypercube_centered

**In plain words:** Fills a list of sample points that cover every dimension evenly, and puts each point at the middle of its slot. Use it to plan test runs of a model with several settings. Only the order is random.

### latin_hypercube_centered_f32

**In plain words:** Does the same as the centered sample with the smaller number type. Use it when memory or speed matters more than many digits, such as a large batch of trial settings. It keeps about seven digits.

### latin_hypercube_centred

**In plain words:** Gives the same centred sample under the British spelling of the name. Use it when your code already uses that spelling. It is marked as old, so new code should use the American spelling.

### latin_hypercube_centred_f32

**In plain words:** Gives the same small-number centred sample under the British spelling of the name. Use it when your code already uses that spelling. It is marked as old, so new code should use the American spelling.

### jittered_grid

**In plain words:** Gives one random point inside each cell of an even grid laid over the unit cube. Use it to cover a map or a space without gaps, for example to place survey spots. The number of points grows fast when you add dimensions.

### reservoir_skip_start

**In plain words:** Sets up the starting weight for picking a fixed-size random sample from a stream of unknown length. Use it once, after you fill the sample with the first items, for example when you keep some lines of a long feed.

### reservoir_skip_next

**In plain words:** Tells you how many stream items to skip and which slot of your sample the next item replaces. Use it after the start step to save work on a long stream, such as a huge log of readings. It also updates the weight.
