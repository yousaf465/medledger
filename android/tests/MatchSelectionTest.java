package local.medledger.companion;
import java.util.Arrays;
public final class MatchSelectionTest {
 static void expect(int actual,int expected){if(actual!=expected)throw new AssertionError(actual+" != "+expected);}
 public static void main(String[] args){
  java.util.List<String> clocks=Arrays.asList("0012","00123","12"),names=Arrays.asList("Ali · 0012","Ali Raza · 00123","Sara · 12");
  expect(MatchSelection.choose(clocks,names,"0012"),0);expect(MatchSelection.choose(clocks,names,"12"),2);expect(MatchSelection.choose(clocks,names," RAZA "),1);expect(MatchSelection.choose(clocks,names,"Ali"),-1);expect(MatchSelection.choose(clocks,names,"unknown"),-1);expect(MatchSelection.choose(clocks,names,""),-1);
  java.util.List<String> meds=Arrays.asList("Panadol","Panadol Extra","Ibuprofen");
  expect(MatchSelection.choose(meds,meds," PANADOL "),0);expect(MatchSelection.choose(meds,meds,"pan"),-1);expect(MatchSelection.choose(meds,meds,"extra"),1);expect(MatchSelection.choose(meds,meds,"IBU"),2);
  java.util.List<String> batches=Arrays.asList("Panadol","Panadol");expect(MatchSelection.choose(batches,batches,"Panadol"),-1);
  System.out.println("11 Android selection cases passed.");
 }
}
