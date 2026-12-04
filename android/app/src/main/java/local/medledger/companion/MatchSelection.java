package local.medledger.companion;
import java.util.List;import java.util.Locale;
final class MatchSelection {
 static String normalize(String value){return value==null?"":value.trim().toLowerCase(Locale.ROOT);}
 static int choose(List<String> exact,List<String> searchable,String query){String q=normalize(query);if(q.isEmpty())return -1;int found=-1,count=0;for(int i=0;i<exact.size();i++)if(normalize(exact.get(i)).equals(q)){found=i;count++;}if(count>0)return count==1?found:-1;found=-1;count=0;for(int i=0;i<searchable.size();i++)if(normalize(searchable.get(i)).contains(q)){found=i;count++;}return count==1?found:-1;}
}
