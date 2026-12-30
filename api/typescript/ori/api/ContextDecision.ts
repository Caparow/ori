import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../BaboonSharedRuntime'

export class ContextDecision implements BaboonGeneratedLatest {
    private readonly _id: string;
    private readonly _revision: bigint;
    private readonly _title: string;
    private readonly _titleTruncated: boolean;
    private readonly _status: string;
    private readonly _archived: boolean;
    private readonly _ancestorHistorical: boolean;
    private readonly _resolution: string | undefined;
    private readonly _answer: string | undefined;
    private readonly _answerTruncated: boolean;

    constructor(id: string, revision: bigint, title: string, titleTruncated: boolean, status: string, archived: boolean, ancestorHistorical: boolean, resolution: string | undefined, answer: string | undefined, answerTruncated: boolean) {
        this._id = id
        this._revision = revision
        this._title = title
        this._titleTruncated = titleTruncated
        this._status = status
        this._archived = archived
        this._ancestorHistorical = ancestorHistorical
        this._resolution = resolution
        this._answer = answer
        this._answerTruncated = answerTruncated
    }

    public get id(): string {
        return this._id;
    }
    public get revision(): bigint {
        return this._revision;
    }
    public get title(): string {
        return this._title;
    }
    public get titleTruncated(): boolean {
        return this._titleTruncated;
    }
    public get status(): string {
        return this._status;
    }
    public get archived(): boolean {
        return this._archived;
    }
    public get ancestorHistorical(): boolean {
        return this._ancestorHistorical;
    }
    public get resolution(): string | undefined {
        return this._resolution;
    }
    public get answer(): string | undefined {
        return this._answer;
    }
    public get answerTruncated(): boolean {
        return this._answerTruncated;
    }

    public toJSON(): Record<string, unknown> {
        return {
            id: this._id,
            revision: this._revision,
            title: this._title,
            titleTruncated: this._titleTruncated,
            status: this._status,
            archived: this._archived,
            ancestorHistorical: this._ancestorHistorical,
            resolution: this._resolution !== undefined ? this._resolution : undefined,
            answer: this._answer !== undefined ? this._answer : undefined,
            answerTruncated: this._answerTruncated
        };
    }

    public with(overrides: {id?: string; revision?: bigint; title?: string; titleTruncated?: boolean; status?: string; archived?: boolean; ancestorHistorical?: boolean; resolution?: string | undefined; answer?: string | undefined; answerTruncated?: boolean}): ContextDecision {
        return new ContextDecision(
            'id' in overrides ? overrides.id! : this._id,
            'revision' in overrides ? overrides.revision! : this._revision,
            'title' in overrides ? overrides.title! : this._title,
            'titleTruncated' in overrides ? overrides.titleTruncated! : this._titleTruncated,
            'status' in overrides ? overrides.status! : this._status,
            'archived' in overrides ? overrides.archived! : this._archived,
            'ancestorHistorical' in overrides ? overrides.ancestorHistorical! : this._ancestorHistorical,
            'resolution' in overrides ? overrides.resolution! : this._resolution,
            'answer' in overrides ? overrides.answer! : this._answer,
            'answerTruncated' in overrides ? overrides.answerTruncated! : this._answerTruncated
        );
    }

    public static fromPlain(obj: {id: string; revision: bigint; title: string; titleTruncated: boolean; status: string; archived: boolean; ancestorHistorical: boolean; resolution: string | undefined; answer: string | undefined; answerTruncated: boolean}): ContextDecision {
        return new ContextDecision(
            obj.id,
            obj.revision,
            obj.title,
            obj.titleTruncated,
            obj.status,
            obj.archived,
            obj.ancestorHistorical,
            obj.resolution,
            obj.answer,
            obj.answerTruncated
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ContextDecision.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ContextDecision.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ContextDecision'
    public baboonTypeIdentifier() {
        return ContextDecision.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return ContextDecision.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return ContextDecision.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return ContextDecision.BaboonMinReaderVersions
    }
    public static jsonCodec(): ContextDecision_JsonCodec {
        return ContextDecision_JsonCodec.instance
    }
    public static binCodec(): ContextDecision_UEBACodec {
        return ContextDecision_UEBACodec.instance
    }
}

export class ContextDecision_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: ContextDecision): unknown {
        if (this !== ContextDecision_JsonCodec.lazyInstance.value) {
          return ContextDecision_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "id": value.id,
            "revision": value.revision.toString(),
            "title": value.title,
            "titleTruncated": value.titleTruncated,
            "status": value.status,
            "archived": value.archived,
            "ancestorHistorical": value.ancestorHistorical,
            "resolution": value.resolution === undefined ? null : value.resolution,
            "answer": value.answer === undefined ? null : value.answer,
            "answerTruncated": value.answerTruncated,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): ContextDecision {
        if (this !== ContextDecision_JsonCodec .lazyInstance.value) {
            return ContextDecision_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new ContextDecision (
            obj["id"] as string,
            BaboonInt64.read(obj["revision"], "i64/u64"),
            obj["title"] as string,
            obj["titleTruncated"] as boolean,
            obj["status"] as string,
            obj["archived"] as boolean,
            obj["ancestorHistorical"] as boolean,
            obj["resolution"] === undefined || obj["resolution"] === null ? undefined : obj["resolution"] === undefined || obj["resolution"] === null ? undefined : obj["resolution"] as string,
            obj["answer"] === undefined || obj["answer"] === null ? undefined : obj["answer"] === undefined || obj["answer"] === null ? undefined : obj["answer"] as string,
            obj["answerTruncated"] as boolean,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ContextDecision_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ContextDecision_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ContextDecision'
    public baboonTypeIdentifier() {
        return ContextDecision_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new ContextDecision_JsonCodec())
    public static get instance(): ContextDecision_JsonCodec {
        return ContextDecision_JsonCodec.lazyInstance.value
    }
}

export class ContextDecision_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: ContextDecision, writer: BaboonBinWriter): void {
        if (this !== ContextDecision_UEBACodec.lazyInstance.value) {
            ContextDecision_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.id);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.revision);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.title);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeBool(buffer, value.titleTruncated);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.status);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeBool(buffer, value.archived);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                
                BinTools.writeBool(buffer, value.ancestorHistorical);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.resolution === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.resolution);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.answer === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.answer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeBool(buffer, value.answerTruncated);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeString(writer, value.id);
            BinTools.writeI64(writer, value.revision);
            BinTools.writeString(writer, value.title);
            BinTools.writeBool(writer, value.titleTruncated);
            BinTools.writeString(writer, value.status);
            BinTools.writeBool(writer, value.archived);
            BinTools.writeBool(writer, value.ancestorHistorical);
            if (value.resolution === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.resolution);
            }
            if (value.answer === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.answer);
            }
            BinTools.writeBool(writer, value.answerTruncated);
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): ContextDecision {
        if (this !== ContextDecision_UEBACodec .lazyInstance.value) {
            return ContextDecision_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 5);
        if (ctx.useIndices && indexCount !== 5) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const id = BinTools.readString(reader);
        const revision = BinTools.readI64(reader);
        const title = BinTools.readString(reader);
        const titleTruncated = BinTools.readBool(reader);
        const status = BinTools.readString(reader);
        const archived = BinTools.readBool(reader);
        const ancestorHistorical = BinTools.readBool(reader);
        const resolution = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const answer = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const answerTruncated = BinTools.readBool(reader);
        return new ContextDecision(
            id,
            revision,
            title,
            titleTruncated,
            status,
            archived,
            ancestorHistorical,
            resolution,
            answer,
            answerTruncated,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ContextDecision_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ContextDecision_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ContextDecision'
    public baboonTypeIdentifier() {
        return ContextDecision_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new ContextDecision_UEBACodec())
    public static get instance(): ContextDecision_UEBACodec {
        return ContextDecision_UEBACodec.lazyInstance.value
    }
}