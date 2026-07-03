public class Var_Args {
    public Var_Args () {
    }

    // Will pack all arguments into an array
    public double get_avg(double... numbers) {
        double sum = 0;

        if (numbers.length == 0)
            return 0;

        for (double number : numbers)
            sum += number;
        return sum / numbers.length;
    }
}
