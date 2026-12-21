import { In as searchquery_In } from './searchquery/in';
import { Out as searchquery_Out } from './searchquery/out';
import { In as searchread_In } from './searchread/in';
import { Out as searchread_Out } from './searchread/out';
export interface SearchService {
    searchQuery(arg: searchquery_In): Promise<searchquery_Out>;
    searchRead(arg: searchread_In): Promise<searchread_Out>;
}
