public class Fish implements Pray, Hunt{
    @Override
    public void flee(){
        System.out.println("Fleeing");
    }

    @Override
    public void hunt(){
        System.out.println("Hunting");
    }
}
